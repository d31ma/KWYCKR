use super::WebCompiler;
use super::typescript_cache::TypeScriptCache;
use crate::Failure;
use crate::KwyckrCode;
use std::fs;
use std::path::Path;
use yckr_core::external_command::{ToolError, ToolOutput, run as run_tool};
use yckr_core::failure::diagnostic;

#[cfg(all(test, unix))]
mod compiler_start_tests;
#[cfg(test)]
mod start_error_tests;
#[cfg(test)]
mod tests;

pub(crate) struct TypeScriptCompiler;

impl TypeScriptCompiler {
    const TOOL_OUTPUT_BYTES: usize = 64 * 1_024;
    const DEADLINE: std::time::Duration = std::time::Duration::from_mins(2);
    const MAX_DETAIL_BYTES: usize = 512;
    const INSTALL_HELP: &'static str = "yckr --kw compiles TypeScript services with the \
        TypeScript compiler. Install typescript 6 or newer as a project dependency or on PATH.";
    const LATE_HELP: &'static str = "The compiler was found, but it was too slow. The usual \
        cause is a slow disk, such as a network disk, or a busy computer. Run the command \
        again, or keep the project and its node_modules folder on a local disk.";

    pub(super) async fn transpile(
        tools_root: &Path,
        project_root: &Path,
        source: &Path,
        portable_source: &str,
        source_bytes: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        let program = crate::typescript_program::TypeScriptProgram::program(tools_root);
        let cached = TypeScriptCache::entry(&program, source, source_bytes);
        let hit = TypeScriptCache::read(cached.as_deref());
        Self::cached_or_transpiled(
            hit,
            cached.as_deref(),
            &program,
            project_root,
            source,
            portable_source,
            source_bytes,
        )
        .await
    }

    pub(super) fn major_version(banner: &str) -> u32 {
        banner
            .split_whitespace()
            .last()
            .and_then(|version| version.split('.').next())
            .and_then(|major| major.parse::<u32>().ok())
            .unwrap_or(0)
    }

    async fn cached_or_transpiled(
        hit: Option<Vec<u8>>,
        cached: Option<&Path>,
        program: &Path,
        project_root: &Path,
        source: &Path,
        portable_source: &str,
        source_bytes: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        if let Some(bytes) = hit {
            return Ok(bytes);
        }
        Self::transpile_uncached(
            cached,
            program,
            project_root,
            source,
            portable_source,
            source_bytes,
        )
        .await
    }

    async fn transpile_uncached(
        cached: Option<&Path>,
        program: &Path,
        project_root: &Path,
        source: &Path,
        portable_source: &str,
        source_bytes: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        let bytes =
            Self::emit_in_stage(program, project_root, source, portable_source, source_bytes)
                .await?;
        TypeScriptCache::store(cached, &bytes);
        Ok(bytes)
    }

    async fn emit_in_stage(
        program: &Path,
        project_root: &Path,
        source: &Path,
        portable_source: &str,
        source_bytes: &[u8],
    ) -> Result<Vec<u8>, Failure> {
        let staged = tempfile::Builder::new()
            .prefix(".tachyon-typescript-")
            .tempdir()
            .map_err(|error| Self::error(portable_source, &error.to_string()))?;
        let source_name = source
            .file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new("view.ts"));
        let staged_source = staged.path().join(source_name);
        fs::write(&staged_source, source_bytes)
            .map_err(|error| Self::error(portable_source, &error.to_string()))?;
        Self::emit(
            program,
            project_root,
            &staged_source,
            staged.path(),
            portable_source,
        )
        .await?;
        let stem = source.file_stem().map_or_else(
            || String::from("view"),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let emitted = staged.path().join(format!("{stem}.js"));
        fs::read(&emitted).map_err(|error| {
            Self::error(
                portable_source,
                &format!("the TypeScript compiler emitted no JavaScript: {error}"),
            )
        })
    }

    async fn check_version(program: &Path, portable_source: &str) -> Result<(), Failure> {
        let mut command = tokio::process::Command::new(program);
        command.arg("--version").stdin(std::process::Stdio::null());
        let version = run_tool(&mut command, Self::DEADLINE, Self::TOOL_OUTPUT_BYTES)
            .await
            .map_err(|error| Self::start_error(portable_source, program, &error))?;
        let banner = String::from_utf8_lossy(&version.stdout);
        if Self::major_version(&banner) >= WebCompiler::MINIMUM_TYPESCRIPT_MAJOR {
            return Ok(());
        }
        Err(Self::error(
            portable_source,
            &format!(
                "found TypeScript '{}', but compiling a TypeScript service requires TypeScript 6 \
                 or newer.",
                banner.trim()
            ),
        ))
    }

    async fn emit(
        program: &Path,
        project_root: &Path,
        staged_source: &Path,
        out_dir: &Path,
        portable_source: &str,
    ) -> Result<(), Failure> {
        let source_argument = staged_source.to_string_lossy().into_owned();
        let out_dir = out_dir.to_string_lossy().into_owned();
        let mut command = tokio::process::Command::new(program);
        command
            .args([
                source_argument.as_str(),
                "--outDir",
                out_dir.as_str(),
                "--target",
                "es2022",
                "--module",
                "esnext",
                "--moduleResolution",
                "bundler",
                "--noCheck",
                "--ignoreConfig",
            ])
            .current_dir(project_root)
            .stdin(std::process::Stdio::null());
        let output = run_tool(&mut command, Self::DEADLINE, Self::TOOL_OUTPUT_BYTES)
            .await
            .map_err(|error| Self::start_error(portable_source, program, &error))?;
        Self::check_emitted(program, &output, portable_source).await
    }

    fn failure_detail(output: &ToolOutput) -> String {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.trim().is_empty() {
            return String::from_utf8_lossy(&output.stderr).into_owned();
        }
        stdout.into_owned()
    }

    async fn check_emitted(
        program: &Path,
        output: &ToolOutput,
        portable_source: &str,
    ) -> Result<(), Failure> {
        if output.status.success() {
            return Ok(());
        }
        Self::check_version(program, portable_source).await?;
        let detail = Self::failure_detail(output);
        let detail = detail.trim();
        Err(Self::error(
            portable_source,
            detail.get(..Self::MAX_DETAIL_BYTES).unwrap_or(detail),
        ))
    }

    fn start_error(portable_source: &str, program: &Path, error: &ToolError) -> Failure {
        if matches!(error, ToolError::TimedOut(_)) {
            return Self::late_error(portable_source, program);
        }
        Self::error(
            portable_source,
            &format!(
                "cannot start the TypeScript compiler '{}': {error}. Install \
                 typescript 6 or newer in the project or on PATH.",
                program.display()
            ),
        )
    }

    fn late_error(portable_source: &str, program: &Path) -> Failure {
        let detail = format!(
            "the TypeScript compiler '{}' did not finish within {} seconds.",
            program.display(),
            Self::DEADLINE.as_secs()
        );
        Self::failure(portable_source, &detail, Self::LATE_HELP)
    }

    fn error(source: &str, detail: &str) -> Failure {
        Self::failure(source, detail, Self::INSTALL_HELP)
    }

    fn failure(source: &str, detail: &str, help: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(1009),
            format!("Cannot compile TypeScript companion '{source}': {detail}"),
            Some(String::from(help)),
            None,
        ))
    }
}
