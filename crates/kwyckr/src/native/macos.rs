use super::host::{
    GeneratedHost, native_io, run_tool, stage_application, write, write_host_source,
};
use crate::Failure;
use crate::KwyckrCode;
use std::path::{Path, PathBuf};
use yckr_core::native_config::NativeApplication;
use yckr_core::native_route_index::NativeRouteIndex;
use yckr_core::quoted_string_escape::quoted_string_escape;
use yckr_core::xml_escape::xml_escape;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct MacOsHostGenerator;

impl MacOsHostGenerator {
    const SWIFT_COMPANION_PRELUDE: &str = concat!(
        include_str!("prelude.swift"),
        include_str!("TacServicePages.swift"),
        include_str!("prelude_apple.swift"),
        include_str!("TacAwaited.swift"),
        include_str!("TacOwnerThread.swift"),
        include_str!("TacSocketError.swift"),
        include_str!("TacPageSocket.swift"),
        include_str!("capabilities/FilePickerResult.swift"),
        include_str!("capabilities/FilePickerStatus.swift"),
        include_str!("capabilities/FilePickerOptions.swift"),
        include_str!("capabilities/FilePicker.swift"),
        include_str!("capabilities/LoginItemStatus.swift"),
        include_str!("capabilities/LoginItem.swift"),
        include_str!("capabilities/NativeCapabilities.swift"),
        include_str!("capabilities/NativeCapabilityScope.swift"),
        include_str!("capabilities/WindowControls.swift"),
        include_str!("capabilities/NativeCapabilityFailure.swift")
    );
    pub(super) const APPLE_JSON_REQUEST: &str = include_str!("apple_json.swift");
    pub(super) async fn generate(
        application: &NativeApplication,
        index: &NativeRouteIndex,
        companions: &[super::registry::NativeCompanionInput],
        web_bundle: &Path,
        stage: &Path,
        options: &super::compiler::NativeBuildOptions,
    ) -> Result<GeneratedHost, Failure> {
        let signing =
            super::mac_os_signing::MacOsSigning::for_release(options.release, &options.settings)?;
        let bundle = stage.join(format!("{}.app", application.executable_name));
        let contents = bundle.join("Contents");
        let resources = contents.join("Resources");
        stage_application(index, web_bundle, stage, &resources)?;

        let companion =
            stage_swift_companion(companions, stage, application.outgoing.yon_origin())?;
        let rust_companion = super::rust::RustCompanion::stage_for_host(
            companions,
            stage,
            application,
            crate::linkage::Linkage::Static,
        )?;
        let swift_path = stage.join("project").join("TachyonHost.swift");
        let call = companion_call(companion.as_deref(), rust_companion.as_deref());
        let pages = super::development_pages::DevelopmentPages::serving(
            options.development_origin.as_ref(),
        );
        write_host_source(
            &swift_path,
            &super::native_view_host_source::NativeViewHostSource::with_keys(
                &swift_source_serving(application, call, index, pages),
                &crate::native_view::NativeViewKeys::read(web_bundle),
            ),
        )?;
        let icon = stage_icon(application, web_bundle, &resources).await?;
        write(
            &contents.join("Info.plist"),
            info_plist(application, icon.as_deref()).as_bytes(),
        )?;
        if !options.package {
            return Ok(GeneratedHost::not_packaged(PathBuf::from(
                "project/TachyonHost.swift",
            )));
        }

        let executable = executable_path(application, &contents)?;
        let swift_version = super::mac_os_executable::MacOsExecutable {
            application,
            stage,
            source: &swift_path,
            companion: companion.as_deref(),
            rust_companion: rust_companion.as_deref(),
        }
        .build(options.macos_architecture, &executable)
        .await?;
        sign_bundle(&bundle).await?;
        let mut application_bundle = PathBuf::from(format!("{}.app", application.executable_name));
        if let Some(signing) = &signing {
            let release = super::mac_os_release::MacOsRelease {
                signing,
                application,
                stage,
                bundle: &bundle,
            };
            application_bundle = release.package().await?;
        }
        Ok(GeneratedHost {
            application_bundle,
            toolchain_name: String::from("swift"),
            toolchain_version: swift_version,
        })
    }
}

fn executable_path(application: &NativeApplication, contents: &Path) -> Result<PathBuf, Failure> {
    let executable_directory = contents.join("MacOS");
    native_io(
        std::fs::create_dir_all(&executable_directory),
        &executable_directory,
    )?;
    Ok(executable_directory.join(&application.executable_name))
}

pub(super) fn stage_swift_companion(
    companions: &[super::registry::NativeCompanionInput],
    stage: &Path,
    yon_origin: Option<&str>,
) -> Result<Option<PathBuf>, Failure> {
    let Some(authored) = super::registry::source(
        companions,
        yckr_core::native_companion::NativeCompanion::Swift,
    )?
    else {
        return Ok(None);
    };
    let staged = stage.join("project").join("TachyonCompanion.swift");
    let prelude = MacOsHostGenerator::SWIFT_COMPANION_PRELUDE;
    let authored = super::swift_yon_http::SwiftYonHttp::linked(&authored, yon_origin);
    let built_in =
        yckr_core::web_event_sources::WebEventSources::native_application_state("swift", &authored);
    write(
        &staged,
        format!("{authored}\n{built_in}{prelude}").as_bytes(),
    )?;
    Ok(Some(staged))
}

#[cfg(test)]
pub(super) const fn companion_prelude() -> &'static str {
    MacOsHostGenerator::SWIFT_COMPANION_PRELUDE
}

pub(super) fn companion_call(swift: Option<&Path>, rust: Option<&Path>) -> &'static str {
    if swift.is_some() && rust.is_some() {
        "{ () -> String in let request = ((try? JSONSerialization.jsonObject(with: Data(payload.utf8))) as? [String: Any]) ?? [:]; if [\"host-dispose\", \"page-dispose\"].contains(request[\"op\"] as? String) { _ = tacNativeInvoke(payload); return tacRustInvoke(payload) }; return tacServiceKnown(request[\"service\"] as? String ?? \"\") ? tacNativeInvoke(payload) : tacRustInvoke(payload) }()"
    } else if swift.is_some() {
        "tacNativeInvoke(payload)"
    } else if rust.is_some() {
        "tacRustInvoke(payload)"
    } else {
        r#"((try? JSONSerialization.jsonObject(with: Data(payload.utf8))) as? [String: Any])?["op"] as? String == "init" ? "{\"value\":{\"fields\":[],\"methods\":[]}}" : "{\"error\":\"This application has no native companion.\"}""#
    }
}

pub(super) fn companion_emit(companion_call: &str) -> &'static str {
    if companion_call.contains("tacRustInvoke") && companion_call.contains("tacNativeInvoke") {
        "TacBridge.emit = kwyckrRelayPublish; tacRustNativeSetEmit(tacRustEmit); tacRustNativeSetCapabilityAdapter(tacRustCapabilityCall, tacRustCapabilityFree); TacRustTasks.install()"
    } else if companion_call.contains("tacRustInvoke") {
        "tacRustNativeSetEmit(tacRustEmit); tacRustNativeSetCapabilityAdapter(tacRustCapabilityCall, tacRustCapabilityFree); TacRustTasks.install()"
    } else if companion_call.contains("tacNativeInvoke") {
        "TacBridge.emit = kwyckrRelayPublish"
    } else {
        "// No companion, so nothing publishes."
    }
}

pub(super) fn unicode_path<'a>(path: &'a Path, message: &str) -> Result<&'a str, Failure> {
    path.to_str()
        .ok_or_else(|| native_tool_failure(KwyckrCode::from_number(1605), message))
}

pub(super) async fn sign_bundle(bundle: &Path) -> Result<(), Failure> {
    let bundle = unicode_path(bundle, "Application path is not valid Unicode.")?;
    run_tool(
        "/usr/bin/codesign",
        &["--force", "--sign", "-", "--timestamp=none", bundle],
    )
    .await
    .map(|_| ())
}

async fn stage_icon(
    application: &NativeApplication,
    web_bundle: &Path,
    resources: &Path,
) -> Result<Option<String>, Failure> {
    let Some(source) = application
        .largest_icon()
        .filter(|_| super::apple_icons::AppleIcons::can_convert())
    else {
        return Ok(None);
    };
    let origin = web_bundle.join(source.trim_start_matches('/'));
    if !origin.is_file() {
        return Ok(None);
    }
    let iconset = resources.join("AppIcon.iconset");
    super::host::native_io(std::fs::create_dir_all(&iconset), &iconset)?;
    write_iconset(&origin, &iconset).await?;
    let icns = resources.join("AppIcon.icns");
    run_tool(
        "iconutil",
        &[
            "-c",
            "icns",
            &iconset.to_string_lossy(),
            "-o",
            &icns.to_string_lossy(),
        ],
    )
    .await?;
    let _ = std::fs::remove_dir_all(&iconset);
    Ok(Some(String::from("AppIcon")))
}

async fn write_iconset(origin: &Path, iconset: &Path) -> Result<(), Failure> {
    for edge in [16u32, 32, 128, 256, 512] {
        for (scale, suffix) in [(1u32, String::new()), (2, String::from("@2x"))] {
            let pixels = edge * scale;
            let output = iconset.join(format!("icon_{edge}x{edge}{suffix}.png"));
            run_tool(
                "sips",
                &[
                    "-z",
                    &pixels.to_string(),
                    &pixels.to_string(),
                    &origin.to_string_lossy(),
                    "--out",
                    &output.to_string_lossy(),
                ],
            )
            .await?;
        }
    }
    Ok(())
}

fn info_plist(application: &NativeApplication, icon: Option<&str>) -> String {
    let icon = icon.map_or_else(String::new, |name| {
        format!("\n<key>CFBundleIconFile</key><string>{name}</string>")
    });
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundleExecutable</key><string>{executable}</string>
<key>CFBundleIdentifier</key><string>{identifier}</string>{icon}
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundleName</key><string>{name}</string>{location}
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{version}</string>{url_types}
<key>CFBundleVersion</key><string>{build}</string>
<key>LSMinimumSystemVersion</key><string>{minimum}</string>
<key>NSHighResolutionCapable</key><true/>{agent}
</dict></plist>
"#,
        name = xml_escape(&application.name),
        executable = application.executable_name,
        identifier = application.application_id,
        version = application.version,
        build = application.build,
        minimum = application
            .minimum_system
            .floor(yckr_contracts::NativeTarget::Macos),
        icon = icon,
        location = [
            application.permissions.location_plist_entries(
                &yckr_core::browser_api_permissions::BrowserApiPermissions::MACOS_LOCATION_KEYS
            ),
            application.permissions.camera_plist_entries(),
            application.permissions.microphone_plist_entries(),
        ]
        .concat(),
        url_types = application
            .links
            .url_types_plist(&application.application_id),
        agent = super::mac_os_tray_source::MacOsTraySource::plist_entry(application),
    )
}

fn window_controls(window: &yckr_core::native_config::WindowConfiguration) -> String {
    let granted = serde_json::to_string(&window.controls).unwrap_or_else(|_| String::from("[]"));
    let mut arms = format!(
        "        case \"window.granted\":\n            let request = kwyckrParseJSONRequest(payload) ?? [:]\n            let granted: [String] = {granted}\n            let control = request[\"control\"] as? String ?? \"\"\n            return granted.contains(control) ? \"{{\\\"granted\\\":true}}\" : \"{{\\\"granted\\\":false}}\"\n"
    );
    if window.grants("minimize") {
        arms.push_str("        case \"window.minimize\":\n            window?.miniaturize(nil)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    if window.grants("maximize") {
        arms.push_str("        case \"window.maximize\":\n            window?.zoom(nil)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    if window.grants("fullscreen") {
        arms.push_str("        case \"window.fullscreen\":\n            window?.toggleFullScreen(nil)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    if window.grants("close") {
        arms.push_str("        case \"window.close\":\n            window?.performClose(nil)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    if window.grants("resize") {
        arms.push_str("        case \"window.resize\":\n            NativeBridge.resize(payload)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    if window.grants("title") {
        arms.push_str("        case \"window.title\":\n            NativeBridge.retitle(payload)\n            return \"{\\\"ok\\\":true}\"\n");
    }
    arms.push_str(super::mac_os_title_bar_source::MacOsTitleBarSource::bridge_case(window));
    arms
}

fn with_window_settings(
    host: &str,
    window: &yckr_core::native_config::WindowConfiguration,
) -> String {
    host.replace("__WINDOW_WIDTH__", &window.width.to_string())
        .replace("__WINDOW_HEIGHT__", &window.height.to_string())
        .replace(
            "__WINDOW_MIN_WIDTH__",
            &window.min_width.unwrap_or(0).to_string(),
        )
        .replace(
            "__WINDOW_MIN_HEIGHT__",
            &window.min_height.unwrap_or(0).to_string(),
        )
        .replace("__WINDOW_CONTROLS__", &window_controls(window))
        .replace(
            "__NATIVE_TITLE_BAR_SETTINGS__",
            &super::mac_os_title_bar_source::MacOsTitleBarSource::settings(window),
        )
        .replace(
            "__NATIVE_WINDOW_APPEARANCE__",
            &super::mac_os_window_appearance::MacOsWindowAppearance::swift(window),
        )
}

#[cfg(test)]
pub(super) fn swift_source(
    application: &NativeApplication,
    companion_call: &str,
    index: &NativeRouteIndex,
) -> String {
    super::native_view_host_source::NativeViewHostSource::with_keys(
        &swift_source_serving(
            application,
            companion_call,
            index,
            super::development_pages::DevelopmentPages::none(),
        ),
        &[],
    )
}

pub(super) fn swift_source_serving(
    application: &NativeApplication,
    companion_call: &str,
    index: &NativeRouteIndex,
    pages: super::development_pages::DevelopmentPages<'_>,
) -> String {
    let rust_shim = MacOsHostGenerator::rust_shim(companion_call);
    let host = MacOsHostGenerator::SWIFT_HOST
        .replace(
            "__TACHYON_JSON_REQUEST__",
            MacOsHostGenerator::APPLE_JSON_REQUEST,
        )
        .replace("__DEVELOPMENT_PAGES__", &pages.swift())
        .replace(
            "__NATIVE_BROWSER_APIS__",
            &[
                super::apple_browser_apis::AppleBrowserApis::SWIFT,
                super::apple_browser_apis::AppleBrowserApis::MACOS_SWIFT,
            ]
            .concat(),
        );
    let host = MacOsHostGenerator::with_login_item(&host, application);
    let framed = with_window_settings(&host, &application.window)
        .replace(
            "__NATIVE_TITLE_BAR__",
            &super::mac_os_title_bar_source::MacOsTitleBarSource::swift_types(),
        )
        .replace(
            super::native_view_host_source::NativeViewHostSource::HOST_PLACEHOLDER,
            super::native_view_host_source::NativeViewHostSource::swift(),
        )
        .replace(
            "__NATIVE_SHIM__",
            &super::host::native_shim(&application.window, yckr_contracts::NativeTarget::Macos),
        )
        .replace("__TACHYON_COMPANION_CALL__", companion_call)
        .replace("__TACHYON_COMPANION_EMIT__", companion_emit(companion_call))
        .replace(
            "__NATIVE_CAPABILITY_MODELS__",
            MacOsHostGenerator::capability_models(companion_call),
        )
        .replace(
            "__NATIVE_FILE_PICKER__",
            include_str!("capabilities/MacOsFilePicker.swift"),
        )
        .replace(
            "__NATIVE_CAPABILITY_ROUTE__",
            include_str!("capabilities/MacOsCapabilityRoute.swift"),
        )
        .replace(
            "__NATIVE_FILE_PICKER_GRANTED__",
            &application
                .native_capabilities
                .iter()
                .any(|grant| grant == "filePicker")
                .to_string(),
        )
        .replace(
            "__NATIVE_CAPABILITY_REGISTER__",
            MacOsHostGenerator::capability_registration(companion_call),
        )
        .replace("__TACHYON_RUST_SHIM__", rust_shim)
        .replace(
            "__NATIVE_SERVICE_TIMERS__",
            MacOsHostGenerator::service_timers(companion_call),
        )
        .replace(
            "__NATIVE_APPLICATION_START__",
            MacOsHostGenerator::application_start(companion_call),
        )
        .replace(
            "__NATIVE_APPLICATION_STOP__",
            MacOsHostGenerator::application_stop(companion_call),
        )
        .replace(
            "__NATIVE_APPLICATION_STATE__",
            include_str!("AppleApplicationState.swift"),
        )
        .replace("__NATIVE_MENUS__", include_str!("menus/MacOsMenus.swift"))
        .replace(
            "__NATIVE_MENU_MODELS__",
            concat!(
                include_str!("menus/MacOsMenuGroup.swift"),
                include_str!("menus/MacOsMenuDestination.swift"),
                include_str!("menus/MacOsMenuShortcut.swift"),
                include_str!("menus/MacOsMenuRoute.swift"),
                include_str!("menus/MacOsMenuNavigation.swift"),
                include_str!("menus/MacOsMenuHistory.swift"),
                include_str!("menus/MacOsMenuWindow.swift"),
                include_str!("menus/MacOsMenuAction.swift"),
                include_str!("menus/MacOsMenuActions.swift"),
                include_str!("menus/MacOsTrayItem.swift"),
                include_str!("menus/MacOsTray.swift"),
                include_str!("menus/MacOsTrayCalls.swift"),
                include_str!("menus/MacOsTrayWindow.swift"),
                include_str!("menus/MacOsPageOwners.swift"),
            ),
        )
        .replace(
            "__NATIVE_MENU_CALLS__",
            super::mac_os_menu_action_source::MacOsMenuActionSource::swift_calls(
                &application.menus,
                companion_call.contains("tacRustInvoke"),
            ),
        );
    MacOsHostGenerator::authored_values(&framed, application, index)
}

#[cfg(test)]
pub(super) const fn host_source() -> &'static str {
    MacOsHostGenerator::SWIFT_HOST
}

impl MacOsHostGenerator {
    const LOGIN_ITEM: &str = concat!(
        include_str!("capabilities/MacOsLoginService.swift"),
        include_str!("capabilities/MacOsMainAppLoginService.swift"),
        include_str!("capabilities/MacOsLoginItem.swift"),
        include_str!("capabilities/MacOsApplicationQuit.swift")
    );

    fn with_login_item(host: &str, application: &NativeApplication) -> String {
        let granted = application
            .native_capabilities
            .iter()
            .any(|grant| grant == "loginItem");
        let quit = application
            .native_capabilities
            .iter()
            .any(|grant| grant == "quit");
        host.replace("__NATIVE_LOGIN_ITEM__", Self::LOGIN_ITEM)
            .replace("__NATIVE_LOGIN_ITEM_GRANTED__", &granted.to_string())
            .replace("__NATIVE_QUIT_GRANTED__", &quit.to_string())
    }

    fn authored_values(
        host: &str,
        application: &NativeApplication,
        index: &NativeRouteIndex,
    ) -> String {
        let app_name = quoted_string_escape(&application.name);
        let grants = quoted_string_escape(
            &serde_json::to_string(&application.native_capabilities)
                .unwrap_or_else(|_| String::from("[]")),
        );
        let menu_routes =
            super::mac_os_menu_source::MacOsMenuSource::declarations(&application.menus);
        let menu_actions = super::mac_os_menu_source::MacOsMenuSource::actions(&application.menus);
        let tray = super::mac_os_tray_source::MacOsTraySource::install(application);
        Self::apple_authored_values(
            host,
            application,
            index,
            &[
                ("__APP_NAME__", &app_name),
                ("__NATIVE_GRANTS__", &grants),
                ("__NATIVE_MENU_ROUTES__", &menu_routes),
                ("__NATIVE_MENU_ACTIONS__", &menu_actions),
                ("__NATIVE_TRAY_INSTALL__", &tray),
                (
                    "__NATIVE_TRAY_HIDES__",
                    super::mac_os_tray_source::MacOsTraySource::hides_window(application),
                ),
                (
                    "__NATIVE_ACTIVATION_POLICY__",
                    super::mac_os_tray_source::MacOsTraySource::activation_policy(application),
                ),
            ],
        )
    }

    pub(super) fn apple_authored_values(
        host: &str,
        application: &NativeApplication,
        index: &NativeRouteIndex,
        platform_values: &[(&str, &str)],
    ) -> String {
        let entry_document = quoted_string_escape(&index.entry_document);
        let entry_route = quoted_string_escape(&index.entry_route);
        let route_documents = yckr_core::native_route_index::swift_routes(index);
        let app_type = format!("{}App", application.executable_name);
        let bundle_id = quoted_string_escape(&application.application_id);
        let policy = quoted_string_escape(&application.content_security_policy());
        let browser_api_grants =
            super::apple_browser_apis::AppleBrowserApis::swift_grants(&application.permissions);
        let deep_links = super::native_deep_link::NativeDeepLink::swift_helper(&application.links);
        let mut values = vec![
            ("__ENTRY_DOCUMENT__", entry_document.as_str()),
            ("__ENTRY_ROUTE__", entry_route.as_str()),
            ("__ROUTE_DOCUMENTS__", route_documents.as_str()),
            ("__APP_TYPE__", app_type.as_str()),
            ("__BUNDLE_ID__", bundle_id.as_str()),
            ("__CONTENT_SECURITY_POLICY__", policy.as_str()),
            ("__NATIVE_BROWSER_API_GRANTS__", browser_api_grants.as_str()),
            ("__NATIVE_DEEP_LINKS__", deep_links.as_str()),
        ];
        values.extend_from_slice(platform_values);
        super::placeholder_fill::PlaceholderFill::once(host, &values)
    }

    fn rust_shim(call: &str) -> &'static str {
        if call.contains("tacRustInvoke") {
            return Self::RUST_SHIM;
        }
        ""
    }

    fn service_timers(call: &str) -> &'static str {
        if call.contains("tacRustInvoke") {
            return include_str!("MacOsServiceTimers.swift");
        }
        ""
    }

    fn application_start(call: &str) -> &'static str {
        if call.contains("tacRustInvoke") {
            return "tacRustNativeSetCapabilityAdapter(tacRustCapabilityCall, tacRustCapabilityFree)\n        guard tacRustNativeApplicationStart() else { Telemetry.shared.record(\"application.start.failed\"); NSApplication.shared.terminate(nil); return }; MacOsServiceTimers.shared.start()";
        }
        ""
    }

    fn application_stop(call: &str) -> &'static str {
        if call.contains("tacRustInvoke") {
            return "MacOsServiceTimers.shared.stop(); tacRustNativeApplicationShutdown()";
        }
        ""
    }

    pub(super) const CAPABILITY_MODELS: &str = concat!(
        include_str!("capabilities/FilePickerStatus.swift"),
        include_str!("capabilities/FilePickerResult.swift"),
        include_str!("capabilities/LoginItemStatus.swift")
    );

    fn capability_models(call: &str) -> &'static str {
        if call.contains("tacNativeInvoke") {
            return "";
        }
        Self::CAPABILITY_MODELS
    }

    pub(super) fn capability_registration(call: &str) -> &'static str {
        if call.contains("tacNativeInvoke") {
            return "NativeCapabilities.call = { capability, payload in MainActor.assumeIsolated { NativeBridge.shared.handle(capability, payload) } }";
        }
        ""
    }

    pub(super) const RUST_SHIM: &str = concat!(
        r#"@_silgen_name("tac_native_invoke")
private func tacRustNativeInvoke(_ request: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>?

@_silgen_name("tac_native_application_start")
private func tacRustNativeApplicationStart() -> Bool

@_silgen_name("tac_native_application_shutdown")
private func tacRustNativeApplicationShutdown()

@_silgen_name("tac_native_free")
private func tacRustNativeFree(_ answer: UnsafeMutablePointer<CChar>?)

@_silgen_name("tac_native_set_emit")
private func tacRustNativeSetEmit(_ emit: @convention(c) (UnsafePointer<CChar>?) -> Void)

@_silgen_name("tac_native_set_capability_adapter")
private func tacRustNativeSetCapabilityAdapter(
    _ call: @convention(c) (UnsafePointer<CChar>?, UnsafePointer<CChar>?, UnsafeMutablePointer<Int>?) -> UnsafeMutablePointer<UInt8>?,
    _ free: @convention(c) (UnsafeMutablePointer<UInt8>?, Int) -> Void
)

private func tacRustCapabilityCall(
    _ capability: UnsafePointer<CChar>?, _ payload: UnsafePointer<CChar>?, _ length: UnsafeMutablePointer<Int>?
) -> UnsafeMutablePointer<UInt8>? {
    guard Thread.isMainThread, let capability, let payload, let length else { return nil }
    let answer = MainActor.assumeIsolated {
        NativeBridge.shared.handle(String(cString: capability), String(cString: payload))
    }
    let bytes = Array(answer.utf8)
    guard !bytes.isEmpty, bytes.count <= 1048576 else { return nil }
    let result = UnsafeMutablePointer<UInt8>.allocate(capacity: bytes.count)
    result.initialize(from: bytes, count: bytes.count)
    length.pointee = bytes.count
    return result
}

private func tacRustCapabilityFree(_ answer: UnsafeMutablePointer<UInt8>?, _ length: Int) {
    answer?.deallocate()
}

private func tacRustInvoke(_ request: String) -> String {
    request.withCString { pointer in
        guard let answer = tacRustNativeInvoke(pointer) else {
            return "{\"error\":\"The companion returned nothing.\"}"
        }
        defer { tacRustNativeFree(answer) }
        return String(cString: answer)
    }
}

private func tacRustEmit(_ payload: UnsafePointer<CChar>?) {
    guard let payload else { return }
    kwyckrRelayPublish(String(cString: payload))
}

@_silgen_name("tac_native_set_dispatch")
private func tacRustNativeSetDispatch(_ dispatch: (@convention(c) () -> Void)?)

@_silgen_name("tac_native_set_http_sender")
private func tacRustNativeSetHttpSender(
    _ sender: (@convention(c) (UInt64, UnsafePointer<CChar>?, UnsafePointer<CChar>?, UnsafePointer<CChar>?, UnsafePointer<UInt8>?, Int, UInt64, Int) -> Void)?
)

@_silgen_name("tac_native_http_answer")
private func tacRustNativeHttpAnswer(
    _ ticket: UInt64, _ status: UInt32, _ body: UnsafePointer<UInt8>?, _ length: Int, _ error: UnsafePointer<CChar>?
)

"#,
        include_str!("TacRustTasks.swift"),
        include_str!("TacRustHttp.swift")
    );

    const SWIFT_HOST: &str = r##"import AppKit
import CoreServices
import WebKit
import Foundation
import ServiceManagement
import UniformTypeIdentifiers

__NATIVE_CAPABILITY_MODELS__
__NATIVE_FILE_PICKER__
__NATIVE_LOGIN_ITEM__
__NATIVE_CAPABILITY_ROUTE__
__TACHYON_RUST_SHIM__
__TACHYON_JSON_REQUEST__
__NATIVE_BROWSER_APIS__
__NATIVE_MENUS__
__NATIVE_MENU_MODELS__
__NATIVE_MENU_CALLS__
__NATIVE_SERVICE_TIMERS__
__NATIVE_TITLE_BAR__
__NATIVE_APPLICATION_STATE__
__NATIVE_WINDOW_APPEARANCE__
__NATIVE_VIEW_HOST__

private let kwyckrEntryDocument = "__ENTRY_DOCUMENT__"
private let kwyckrTrayHidesWindow = __NATIVE_TRAY_HIDES__
private let kwyckrRouteDocuments: [String: String] = __ROUTE_DOCUMENTS__
__NATIVE_DEEP_LINKS__

private func kwyckrRoute(_ path: String) -> String? {
    guard path.utf8.count <= 2048, !path.contains("\\"), !path.split(separator: "/").contains("..") else { return nil }
    if kwyckrRouteDocuments[path] != nil { return path }
    if let document = kwyckrRouteDocuments.first(where: { "/" + $0.value == path }) { return document.key }
    let parts = path.split(separator: "/")
    let patterns = kwyckrRouteDocuments.keys.sorted {
        let a = $0.split(separator: "/").filter { !$0.hasPrefix("_") }.count
        let b = $1.split(separator: "/").filter { !$0.hasPrefix("_") }.count
        return a == b ? $0 < $1 : a > b
    }
    for route in patterns {
        let expected = route.split(separator: "/")
        if expected.count == parts.count && zip(expected, parts).allSatisfy({ $0.0.hasPrefix("_") || $0.0 == $0.1 }) { return route }
    }
    return nil
}

private func kwyckrDocument(_ path: String) -> String? {
    if let route = kwyckrRoute(path) { return kwyckrRouteDocuments[route] }
    let parts = path.split(separator: "/")
    guard parts.count > 1 else { return nil }
    for count in stride(from: parts.count - 1, through: 1, by: -1) {
        let prefix = "/" + parts.prefix(count).joined(separator: "/")
        if let route = kwyckrRoute(prefix), route.contains("/_"), let document = kwyckrRouteDocuments[route] {
            let directory = (document as NSString).deletingLastPathComponent
            return directory + "/" + parts.dropFirst(count).joined(separator: "/")
        }
    }
    return nil
}

@MainActor
private final class Telemetry {
    static let shared = Telemetry()
    var route = "__ENTRY_ROUTE__"

    func record(_ event: String) {
        let allowed = String(event.prefix(128))
        let directory = FileManager.default.urls(for: .libraryDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Logs/Tachyon", isDirectory: true)
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let url = directory.appendingPathComponent("__BUNDLE_ID__.jsonl")
        let entry = "{\"event\":\"" + allowed + "\",\"route\":\"" + String(route.prefix(256)) + "\"}\n"
        guard let data = entry.data(using: .utf8) else { return }
        if !FileManager.default.fileExists(atPath: url.path) {
            FileManager.default.createFile(atPath: url.path, contents: data)
        } else if let handle = try? FileHandle(forWritingTo: url) {
            try? handle.seekToEnd()
            try? handle.write(contentsOf: data)
            try? handle.close()
        }
    }
}

__DEVELOPMENT_PAGES__

private final class KwyckrAssetSchemeHandler: NSObject, WKURLSchemeHandler {
    static let shared = KwyckrAssetSchemeHandler()

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        if MacOsCapabilityRoute.start(webView, task) { return }
        guard let url = task.request.url,
              url.scheme == "tachyon-app",
              url.host == "bundle", url.port == nil, url.user == nil, url.password == nil,
              let resources = Bundle.main.resourceURL
        else {
            task.didFailWithError(NSError(domain: "KwyckrAsset", code: 1))
            return
        }
        let root = resources.appendingPathComponent("WebBundle").standardizedFileURL
        var path = url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        if let document = kwyckrDocument(url.path) { path = document }
        if TacDevelopmentPages.start(task, path, "__CONTENT_SECURITY_POLICY__") { return }
        var file = root.appendingPathComponent(path).standardizedFileURL
        var isDirectory: ObjCBool = false
        if !FileManager.default.fileExists(atPath: file.path, isDirectory: &isDirectory)
            || isDirectory.boolValue {
            file = root.appendingPathComponent(path)
                .appendingPathComponent("index.html").standardizedFileURL
        }
        file = file.resolvingSymlinksInPath()
        guard !path.split(separator: "/").contains(".."),
              file.path.hasPrefix(root.resolvingSymlinksInPath().path + "/"),
              let attributes = try? FileManager.default.attributesOfItem(atPath: file.path),
              let size = attributes[.size] as? NSNumber, size.uint64Value <= 16 * 1024 * 1024,
              let data = try? Data(contentsOf: file)
        else {
            task.didFailWithError(NSError(domain: "KwyckrAsset", code: 2))
            return
        }
        let response = HTTPURLResponse(
            url: url,
            statusCode: 200,
            httpVersion: "HTTP/1.1",
            headerFields: [
                "Content-Type": KwyckrAssetSchemeHandler.mimeType(file.pathExtension),
                "Content-Length": String(data.count),
                "Content-Security-Policy": "__CONTENT_SECURITY_POLICY__",
                "X-Content-Type-Options": "nosniff",
            ]
        )
        guard let response else {
            task.didFailWithError(NSError(domain: "KwyckrAsset", code: 3))
            return
        }
        task.didReceive(response)
        task.didReceive(data)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {
        MacOsCapabilityRoute.stop(task)
        TacDevelopmentPages.stop(task)
    }

    private static func mimeType(_ extensionName: String) -> String {
        switch extensionName.lowercased() {
        case "html": return "text/html"
        case "css": return "text/css"
        case "js", "mjs": return "text/javascript"
        case "json", "map": return "application/json"
        case "svg": return "image/svg+xml"
        case "png": return "image/png"
        case "jpg", "jpeg": return "image/jpeg"
        case "webp": return "image/webp"
        case "woff2": return "font/woff2"
        case "wasm": return "application/wasm"
        default: return "application/octet-stream"
        }
    }
}


@MainActor
private final class NativeBridge: NSObject, WKScriptMessageHandlerWithReply {
    static let shared = NativeBridge()
    weak var webView: WKWebView?
    var trayPages: [WKWebView] = []
    weak var window: NSWindow?
    weak var titleBar: MacOsTitleBar?
    var pages: [WKWebView] { [webView].compactMap { $0 } + trayPages }

    func userContentController(
        _ controller: WKUserContentController,
        didReceive message: WKScriptMessage,
        replyHandler: @escaping (Any?, String?) -> Void
    ) {
        guard let webView = message.webView, owns(webView),
              message.frameInfo.isMainFrame,
              message.frameInfo.request.url?.scheme == "tachyon-app",
              message.frameInfo.request.url?.host == "bundle",
              message.frameInfo.request.url?.port == nil, message.frameInfo.request.url?.user == nil,
              message.frameInfo.request.url?.password == nil,
              let body = message.body as? [String: Any],
              let capability = body["capability"] as? String
        else {
            replyHandler(nil, "malformed host call")
            return
        }
        let payload = body["payload"] as? String ?? "{}"
        if MacOsTrayCalls.handles(capability) {
            replyHandler("{\"error\":\"Only an application service changes the tray item.\"}", nil)
            return
        }
        if isTrayPage(webView), let refusal = NativeBridge.trayRefusal(capability) {
            replyHandler(refusal, nil)
            return
        }
        if NativeViewMessages.handles(capability) {
            replyHandler(NativeViewLayer.shared.call(capability, payload, message.webView), nil)
            return
        }
        if capability.hasPrefix(AppleBrowserApis.cryptoPrefix) {
            AppleBrowserApis.shared.crypto(capability, payload) { replyHandler($0, nil) }
            return
        }
        guard capability.utf8.count <= 64,
              let request = kwyckrParseJSONRequest(payload) else {
            replyHandler(nil, "invalid or oversized host call"); return
        }
        if capability == "companion.invoke" {
            guard let operation = request["op"] as? String,
                  ["init", "get", "set", "call", "event", "dispose"].contains(operation),
                  let path = message.frameInfo.request.url?.path,
                  let route = kwyckrRoute(path), request["route"] as? String == route else {
                replyHandler(nil, "companion route does not belong to this page"); return
            }
            MacOsPageOwners.shared.note(webView, request)
        }
        if capability.hasPrefix("browserApi.") {
            AppleBrowserApis.shared.call(capability, request, webView) { replyHandler($0, nil) }
            return
        }
        guard let canonicalPayload = kwyckrCanonicalJSONRequest(request) else {
            replyHandler(nil, "invalid or oversized host call"); return
        }
        replyHandler(handle(capability, canonicalPayload), nil)
    }

    func isTrayPage(_ page: WKWebView) -> Bool {
        trayPages.contains { (known: WKWebView) -> Bool in known === page }
    }

    private func owns(_ page: WKWebView) -> Bool {
        pages.contains { (known: WKWebView) -> Bool in known === page }
    }

    private static func trayRefusal(_ capability: String) -> String? {
        if capability == "window.granted" { return "{\"granted\":false}" }
        if capability.hasPrefix("filePicker.") { return "{\"status\":\"unavailable\"}" }
        guard capability.hasPrefix("window.") || NativeViewMessages.handles(capability) else { return nil }
        return "{\"error\":\"Only the main window answers this call.\"}"
    }

    static func resize(_ payload: String) {
        let data = payload.data(using: .utf8) ?? Data()
        let parsed = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
        guard let window = NativeBridge.shared.window else { return }
        let width = (parsed["width"] as? NSNumber)?.doubleValue ?? Double(window.frame.width)
        let height = (parsed["height"] as? NSNumber)?.doubleValue ?? Double(window.frame.height)
        guard width.isFinite, height.isFinite,
              (64...16384).contains(width), (64...16384).contains(height) else { return }
        window.setContentSize(NSSize(width: width, height: height))
    }

    static func retitle(_ payload: String) {
        let data = payload.data(using: .utf8) ?? Data()
        let parsed = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any] ?? [:]
        guard let title = parsed["title"] as? String else { return }
        let requested = String(title.prefix(256))
        NativeBridge.shared.window?.title = NativeBridge.shared.titleBar?.accessibleTitle(requested) ?? requested
    }

    fileprivate func handle(_ capability: String, _ payload: String) -> String {
        if capability.hasPrefix("window."), capability != "window.granted", window == nil {
            return "{\"error\":\"Native window unavailable.\"}"
        }
        if MacOsTrayCalls.handles(capability) { return MacOsTrayCalls.answer(capability, payload) }
        if capability.hasPrefix("filePicker."), let request = kwyckrParseJSONRequest(payload) {
            return MacOsFilePicker.shared.call(String(capability.dropFirst(11)), request)
        }
        if capability == MacOsApplicationQuit.capability { return MacOsApplicationQuit.shared.call() }
        if capability.hasPrefix(MacOsLoginItem.prefix) {
            return MacOsMainAppLoginService.item.call(String(capability.dropFirst(MacOsLoginItem.prefix.count)))
        }
        switch capability {
__WINDOW_CONTROLS__
        case "companion.invoke":
            return __TACHYON_COMPANION_CALL__
        default:
            return "{\"ok\":false,\"error\":\"macos host answers companion.invoke, not '\(NativeBridge.safeName(capability))'\"}"
        }
    }

    private static func jsonString(_ value: String) -> String {
        let data = (try? JSONSerialization.data(withJSONObject: [value])) ?? Data("[\"/\"]".utf8)
        let text = String(data: data, encoding: .utf8) ?? "[\"/\"]"
        return String(text.dropFirst().dropLast())
    }

    private static func safeName(_ value: String) -> String {
        let allowed = value.prefix(64).filter { character in
            character.isLetter || character.isNumber || character == "." || character == "_" || character == "-"
        }
        return allowed.isEmpty ? "unnamed" : String(allowed)
    }
}

private func kwyckrRelayPublish(_ payload: String) {
    guard let quoted = try? JSONSerialization.data(withJSONObject: payload, options: [.fragmentsAllowed]),
          let literal = String(data: quoted, encoding: .utf8) else { return }
    Task { @MainActor in
        let script = "globalThis.__tachyonCompanionPublish(JSON.parse(" + literal + "))"
        NativeBridge.shared.pages.forEach { (page: WKWebView) -> Void in page.evaluateJavaScript(script) }
    }
}

@MainActor
private final class AppDelegate: NSObject, NSApplicationDelegate, NSWindowDelegate, WKNavigationDelegate, WKUIDelegate {
    private var window: NSWindow?
    private var webView: WKWebView?
    private var menus: MacOsMenus?
    private var titleBar: MacOsTitleBar?
    private var terminated = false
    private var launchTarget: String?
    private var launched = false

    func applicationWillFinishLaunching(_ notification: Notification) {
        NSAppleEventManager.shared().setEventHandler(
            self, andSelector: #selector(openLink(_:withReplyEvent:)),
            forEventClass: AEEventClass(kInternetEventClass), andEventID: AEEventID(kAEGetURL))
    }

    @objc private func openLink(_ event: NSAppleEventDescriptor, withReplyEvent reply: NSAppleEventDescriptor) {
        guard let link = event.paramDescriptor(forKeyword: keyDirectObject)?.stringValue else { return }
        _ = open(link: link)
    }

    func application(_ application: NSApplication, continue activity: NSUserActivity,
                     restorationHandler: @escaping ([any NSUserActivityRestoring]) -> Void) -> Bool {
        guard activity.activityType == NSUserActivityTypeBrowsingWeb,
              let link = activity.webpageURL?.absoluteString else { return false }
        return open(link: link)
    }

    private func open(link: String) -> Bool {
        guard let target = TacDeepLink.target(link), let url = URL(string: target) else { return false }
        Telemetry.shared.record("link.opened")
        if let view = webView {
            view.load(URLRequest(url: url))
        } else {
            launchTarget = target
            if launched && !terminated { openWindow() }
        }
        window?.makeKeyAndOrderFront(nil)
        NSApplication.shared.activate(ignoringOtherApps: true)
        return true
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        MacOsFilePicker.shared.granted = __NATIVE_FILE_PICKER_GRANTED__
        MacOsMainAppLoginService.item.granted = __NATIVE_LOGIN_ITEM_GRANTED__
        MacOsApplicationQuit.shared.granted = __NATIVE_QUIT_GRANTED__
        AppleBrowserApis.shared.granted = __NATIVE_BROWSER_API_GRANTS__
        __NATIVE_CAPABILITY_REGISTER__
        __NATIVE_TRAY_INSTALL__
        __NATIVE_APPLICATION_START__
        Telemetry.shared.record("controller.created")
        openWindow()
        AppleApplicationState.shared.watch([
            NSApplication.didResignActiveNotification: "background",
            NSApplication.didHideNotification: "background",
            NSWindow.didMiniaturizeNotification: "background",
            NSApplication.didBecomeActiveNotification: "foreground",
            NSApplication.didUnhideNotification: "foreground",
            NSWindow.didDeminiaturizeNotification: "foreground",
        ])
        launched = true
        NSApplication.shared.activate(ignoringOtherApps: true)
        Telemetry.shared.record("bridge.ready")
    }

    private func pageConfiguration(_ settings: String) -> WKWebViewConfiguration {
        let configuration = WKWebViewConfiguration()
        configuration.setURLSchemeHandler(KwyckrAssetSchemeHandler.shared, forURLScheme: "tachyon-app")
        configuration.websiteDataStore = .default()
        AppleMediaCapture.prepare(configuration, AppleBrowserApis.shared.granted)
        let shim = WKUserScript(
            source: KWYCKR_NATIVE_SHIM + "\nglobalThis.__tachyonNativeFilePicker = true; globalThis.__tachyonNativeFilePickerRoute = true; globalThis.__nativeLoginItemEnabled = true; globalThis.__nativeApplicationQuit = true; globalThis.__tachyonNativeGrants = __NATIVE_GRANTS__; globalThis.__nativeViewsEnabled = __NATIVE_VIEWS_ENABLED__;" + settings,
            injectionTime: .atDocumentStart,
            forMainFrameOnly: true
        )
        configuration.userContentController.addUserScript(shim)
        configuration.userContentController.addScriptMessageHandler(
            NativeBridge.shared,
            contentWorld: .page,
            name: "tachyon"
        )
        return configuration
    }

    private func prepare(_ view: WKWebView) {
        view.navigationDelegate = self
        view.uiDelegate = self
        view.allowsBackForwardNavigationGestures = true
        view.setValue(false, forKey: "drawsBackground")
    }

    private func trayPage(_ route: String) -> WKWebView {
        let view = WKWebView(frame: .zero, configuration: pageConfiguration(KWYCKR_TRAY_PAGE_SETTINGS))
        prepare(view)
        view.setAccessibilityIdentifier("tray-page")
        NativeBridge.shared.trayPages.append(view)
        AppleBrowserApis.shared.prepare(view) {
            if let url = AppDelegate.address(route) { view.load(URLRequest(url: url)) }
        }
        return view
    }

    private static func address(_ route: String) -> URL? {
        URL(string: "tachyon-app://bundle" + route)
    }

    private func openWindow() {
        let configuration = pageConfiguration("")
        let view = MacOsTitleBarWebView(frame: .zero, configuration: configuration)
        prepare(view)
        view.setAccessibilityIdentifier("tachyon-application")
        webView = view
        NativeBridge.shared.webView = view
        __TACHYON_COMPANION_EMIT__

        let titleBar = MacOsTitleBar(__NATIVE_TITLE_BAR_SETTINGS__)
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: __WINDOW_WIDTH__, height: __WINDOW_HEIGHT__),
            styleMask: titleBar.styleMask,
            backing: .buffered,
            defer: false
        )
        window.title = "__APP_NAME__"
        window.contentView = NativeViewContainer.content(view)
        window.center()
        window.contentMinSize = NSSize(width: __WINDOW_MIN_WIDTH__, height: __WINDOW_MIN_HEIGHT__)
        window.collectionBehavior.insert(.fullScreenPrimary)
        window.isReleasedWhenClosed = false
        window.delegate = self
        titleBar.install(window, view)
        MacOsWindowAppearance.prepare(window, view)
        self.titleBar = titleBar
        NativeBridge.shared.titleBar = titleBar
        window.makeKeyAndOrderFront(nil)
        MacOsWindowAppearance.open(window)
        self.window = window
        NativeBridge.shared.window = window
        installMenus(view, window)

        let first = launchTarget.flatMap { URL(string: $0) } ?? URL(string: "tachyon-app://bundle/" + kwyckrEntryDocument)!
        launchTarget = nil
        AppleBrowserApis.shared.prepare(view) {
            view.load(URLRequest(url: first))
        }
    }

    private func installMenus(_ view: WKWebView?, _ window: NSWindow?) {
        let menus = MacOsMenus()
        let menuNavigation = MacOsMenuNavigation(view, window, kwyckrRouteDocuments, __NATIVE_MENU_ROUTES__)
        let menuActions = MacOsMenuActions(view, window, __NATIVE_MENU_ACTIONS__, kwyckrMenuReady, kwyckrMenuPerform)
        menus.install(NSApplication.shared, window, "__APP_NAME__", menuNavigation, menuActions,
                      MacOsMenuHistory(view, window))
        self.menus = menus
    }

    private func showWindow(_ route: String?) {
        let target = route.flatMap(AppDelegate.address)
        if let window, let webView {
            if let target { webView.load(URLRequest(url: target)) }
            window.makeKeyAndOrderFront(nil)
        } else if !terminated {
            launchTarget = target?.absoluteString
            openWindow()
        }
        NSApplication.shared.activate(ignoringOtherApps: true)
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        guard kwyckrTrayHidesWindow, MacOsTrayCalls.showsItem, sender === window, !terminated else { return true }
        sender.orderOut(nil)
        Telemetry.shared.record("window.hidden")
        return false
    }

    func windowWillClose(_ notification: Notification) {
        guard let closing = notification.object as? NSWindow, closing === window else { return }
        if let webView { dispose(webView) }
        webView?.navigationDelegate = nil
        webView?.stopLoading()
        closing.delegate = nil
        webView = nil
        window = nil
        titleBar = nil
        NativeBridge.shared.webView = nil
        NativeBridge.shared.window = nil
        NativeBridge.shared.titleBar = nil
        installMenus(nil, nil)
        Telemetry.shared.record("window.closed")
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if window == nil && !terminated {
            openWindow()
            Telemetry.shared.record("window.reopened")
        }
        return true
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard let url = action.request.url else { decisionHandler(.cancel); return }
        if url.scheme == "tachyon-app" && url.host == "bundle" && url.port == nil && url.user == nil && url.password == nil { decisionHandler(.allow); return }
        decisionHandler(.cancel)
        let scheme = url.scheme?.lowercased() ?? ""
        let web = ["https", "http"].contains(scheme) && url.host?.isEmpty == false && url.user == nil && url.password == nil
        let mail = scheme == "mailto" && url.absoluteString.count > "mailto:".count
        if action.targetFrame?.isMainFrame != false && (web || mail) {
            NSWorkspace.shared.open(url)
        }
    }

    func webView(_ webView: WKWebView, requestMediaCapturePermissionFor origin: WKSecurityOrigin, initiatedByFrame frame: WKFrameInfo, type: WKMediaCaptureType, decisionHandler: @escaping @MainActor (WKPermissionDecision) -> Void) {
        decisionHandler(AppleMediaCapture.decision(origin, type, AppleBrowserApis.shared.granted))
    }

    func webView(_ webView: WKWebView, runOpenPanelWith parameters: WKOpenPanelParameters, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping @MainActor ([URL]?) -> Void) {
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = parameters.allowsMultipleSelection
        panel.canChooseDirectories = false
        panel.canChooseFiles = true
        panel.begin { response in
            completionHandler(response == .OK ? panel.urls : nil)
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        Telemetry.shared.record("controller.mounted")
        Telemetry.shared.record("controller.active")
        AppleApplicationState.shared.post()
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        dispose(webView)
    }

    private func dispose(_ page: WKWebView) {
        if !NativeBridge.shared.isTrayPage(page) { NativeViewLayer.shared.removeAll() }
        guard NativeBridge.shared.pages.contains(where: { (other: WKWebView) -> Bool in other !== page }) else {
            kwyckrDisposeCompanions()
            MacOsFilePicker.shared.disposeAll()
            return
        }
        if !NativeBridge.shared.isTrayPage(page) { MacOsFilePicker.shared.disposeAll() }
        MacOsPageOwners.shared.release(page).forEach(kwyckrInvokeCompanion)
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        Telemetry.shared.record("route.failed")
    }

    func applicationWillTerminate(_ notification: Notification) {
        guard !terminated else { return }
        terminated = true
        kwyckrDisposeCompanions()
        MacOsFilePicker.shared.disposeAll()
        __NATIVE_APPLICATION_STOP__
        Telemetry.shared.record("controller.destroyed")
    }
}

@MainActor
private func kwyckrDisposeCompanions() {
    MacOsPageOwners.shared.forget()
    kwyckrInvokeCompanion("{\"op\":\"host-dispose\"}")
}

@MainActor
private func kwyckrInvokeCompanion(_ payload: String) {
    _ = __TACHYON_COMPANION_CALL__
}

private let KWYCKR_TRAY_PAGE_SETTINGS = "\nglobalThis.__tachyonNativeFilePicker = false; globalThis.__tachyonNativeFilePickerRoute = false; globalThis.__nativeViewsEnabled = false;"

private let KWYCKR_NATIVE_SHIM = #"""
__NATIVE_SHIM__
"""#

@main
private struct __APP_TYPE__ {
    static func main() {
        let application = NSApplication.shared
        let delegate = AppDelegate()
        application.delegate = delegate
        application.setActivationPolicy(__NATIVE_ACTIVATION_POLICY__)
        withExtendedLifetime(delegate) { application.run() }
    }
}
"##;
}

use yckr_core::native_tool_failure::native_tool_failure;

#[cfg(test)]
mod tests {
    use super::{companion_call, info_plist, swift_source};
    use yckr_core::native_config::NativeApplication;

    fn application() -> NativeApplication {
        NativeApplication {
            name: String::from("Native Catalog"),
            executable_name: String::from("NativeCatalog"),
            application_id: String::from("dev.kwyckr.native-catalog"),
            version: String::from("1.0.0"),
            build: 1,
            entry_route: String::from("/"),
            icons: Vec::new(),
            window: yckr_core::native_config::WindowConfiguration::default(),
            native_capabilities: Vec::new(),
            menus: yckr_core::native_menu_config::NativeMenuConfig::default(),
            rust: yckr_core::native_rust_project::NativeRustProject::default(),
            outgoing: yckr_core::native_outgoing_hosts::NativeOutgoingHosts::default(),
            permissions: yckr_core::browser_api_permissions::BrowserApiPermissions::default(),
            minimum_system: yckr_core::minimum_system::MinimumSystem::default(),
            description: String::new(),
            trays: Vec::new(),
            tray_window: None,
            links: yckr_core::native_links::NativeLinks::default(),
            media: yckr_core::media_member::MediaMember::default(),
        }
    }

    fn index() -> yckr_core::native_route_index::NativeRouteIndex {
        yckr_core::native_route_index::NativeRouteIndex {
            contract_version: 2,
            entry_route: String::from("/"),
            entry_document: String::from("index.html"),
            routes: Vec::new(),
        }
    }

    fn catalog_swift_source(call: &str) -> String {
        swift_source(&application(), call, &index())
    }

    #[test]
    fn the_host_is_a_window_around_the_applications_own_bundle() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        assert!(source.contains("controller.created"));
        assert!(source.contains("controller.destroyed"));
        assert!(source.contains("KwyckrAssetSchemeHandler"));
        assert!(source.contains("tachyon-app://bundle/"));
        assert!(source.contains("tacNativeInvoke(payload)"));
        assert!(source.contains("WKScriptMessageHandlerWithReply"));
        assert!(source.contains("didStartProvisionalNavigation"));
        assert!(source.contains("kwyckrDisposeCompanions()"));
        assert!(
            source.contains(
                r#"["init", "get", "set", "call", "event", "dispose"].contains(operation)"#
            )
        );
        assert!(source.contains("__tachyonNativeHostCall"));
        assert!(!source.contains("case \"control.button\""));
        assert!(!source.contains("nodeView"));
    }

    #[test]
    fn the_host_draws_native_views_only_through_the_checked_bridge() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        assert!(source.contains(
            "replyHandler(NativeViewLayer.shared.call(capability, payload, message.webView), nil)"
        ));
        assert!(source.contains("static let registryText = \"[]\""));
        assert!(source.contains("NativeViewLayer.shared.removeAll()"));
        assert!(source.contains("window.contentView = NativeViewContainer.content(view)"));
        assert!(source.contains("final class NativeViewContainer: NSView"));
        assert!(source.contains("NativeViewContainer.holds(window.contentView, view)"));
        assert!(!source.contains("__NATIVE_VIEW_"));
        let origin = source.find("message.frameInfo.isMainFrame");
        let hook = source.find("NativeViewMessages.handles(capability)");
        assert!(matches!((origin, hook), (Some(origin), Some(hook)) if origin < hook));
    }

    #[test]
    fn a_rust_host_starts_timers_after_the_services_and_stops_them_first() {
        let source = catalog_swift_source("tacRustInvoke(payload)");
        let services = source.find("guard tacRustNativeApplicationStart()");
        let timers = source.find("; MacOsServiceTimers.shared.start()");
        assert!(matches!((services, timers), (Some(services), Some(timers)) if services < timers));
        assert!(
            source.contains("MacOsServiceTimers.shared.stop(); tacRustNativeApplicationShutdown()")
        );
        assert!(!source.contains("__NATIVE_SERVICE_TIMERS__"));
    }

    #[test]
    fn a_host_without_rust_services_has_no_timers() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        assert!(!source.contains("MacOsServiceTimers"));
    }

    #[test]
    fn a_page_file_input_opens_the_system_open_panel() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        assert!(source.contains("WKNavigationDelegate, WKUIDelegate {"));
        assert!(source.contains("view.uiDelegate = self"));
        assert!(source.contains(
            "runOpenPanelWith parameters: WKOpenPanelParameters, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping @MainActor ([URL]?) -> Void"
        ));
        assert!(
            source.contains("panel.allowsMultipleSelection = parameters.allowsMultipleSelection")
        );
    }

    #[test]
    fn a_host_without_a_companion_names_no_companion_symbol() {
        let source = catalog_swift_source(companion_call(None, None));
        assert!(!source.contains("tacNativeInvoke"));
        assert!(source.contains("has no native companion"));
    }

    #[test]
    fn mixed_companions_are_selected_without_constructing_and_both_are_disposed() {
        let path = std::path::Path::new("companion");
        let call = companion_call(Some(path), Some(path));
        assert!(call.contains("tacServiceKnown"));
        assert!(!call.contains("tacServiceMembers"));
        assert!(call.contains(r#"if ["host-dispose", "page-dispose"].contains(request["op"] as? String) { _ = tacNativeInvoke(payload); return tacRustInvoke(payload) }"#));
    }

    #[test]
    fn a_rust_companion_host_resumes_rust_tasks_and_sends_their_http() {
        let path = std::path::Path::new("companion");
        let source = catalog_swift_source(companion_call(None, Some(path)));
        for expected in [
            "TacRustTasks.install()",
            "@_silgen_name(\"tac_native_set_dispatch\")",
            "@_silgen_name(\"tac_native_set_http_sender\")",
            "@_silgen_name(\"tac_native_http_answer\")",
            "DispatchQueue.main.async { self.run() }",
        ] {
            assert!(source.contains(expected), "{expected}");
        }
        let swift = catalog_swift_source(companion_call(Some(path), None));
        assert!(!swift.contains("TacRustTasks"));
    }

    #[test]
    fn an_application_name_that_looks_like_a_placeholder_stays_text() {
        let mut named = application();
        named.name = String::from("__NATIVE_FILE_PICKER_GRANTED__ __ROUTE_DOCUMENTS__");
        let source = swift_source(&named, "tacNativeInvoke(payload)", &index());
        assert!(
            source
                .contains(r#"window.title = "__NATIVE_FILE_PICKER_GRANTED__ __ROUTE_DOCUMENTS__""#)
        );
        assert!(!source.contains("window.title = \"false"));
    }

    #[test]
    fn plist_declares_a_launchable_bundle() {
        let plist = info_plist(&application(), Some("AppIcon"));
        assert!(plist.contains("dev.kwyckr.native-catalog"));
        assert!(plist.contains("NativeCatalog"));
        assert!(plist.contains("<key>LSMinimumSystemVersion</key><string>13.0</string>"));
    }

    #[test]
    fn a_raised_floor_reaches_the_plist_and_the_compiler_target() {
        let mut raised = application();
        raised.minimum_system = raised.minimum_system.with_floor(
            yckr_contracts::NativeTarget::Macos,
            yckr_core::system_version::SystemVersion::new(15, 2),
        );
        let plist = info_plist(&raised, None);
        assert!(plist.contains("<key>LSMinimumSystemVersion</key><string>15.2</string>"));
        assert!(
            crate::native::mac_os_executable::MacOsExecutable::swift_target(&raised, None)
                .ends_with("-apple-macosx15.2")
        );
    }

    #[test]
    fn swiftc_targets_the_minimum_system_on_every_slice() {
        let executable = crate::native::mac_os_executable::MacOsExecutable::swift_target;
        let slice = crate::native::mac_os_slice::MacOsSlice::build_machine();
        assert_eq!(
            crate::native::mac_os_architecture::MacOsArchitecture::build_machine().slices(),
            [slice]
        );
        assert_eq!(executable(&application(), None), slice.swift_target("13.0"));
        assert_eq!(
            executable(
                &application(),
                Some(crate::native::mac_os_slice::MacOsSlice::X64)
            ),
            "x86_64-apple-macosx13.0"
        );
    }

    #[test]
    fn plist_carries_the_version_and_the_build() {
        let mut application = application();
        application.version = String::from("2.1.0");
        application.build = 7;
        let plist = info_plist(&application, None);
        assert!(plist.contains("<key>CFBundleShortVersionString</key><string>2.1.0</string>"));
        assert!(plist.contains("<key>CFBundleVersion</key><string>7</string>"));
    }

    #[test]
    fn plist_names_the_icon_file_only_when_an_icon_was_staged() {
        let plist = info_plist(&application(), Some("AppIcon"));
        assert!(plist.contains("\n<key>CFBundleIconFile</key><string>AppIcon</string>"));
        assert!(!info_plist(&application(), None).contains("CFBundleIconFile"));
    }

    #[test]
    fn plist_carries_the_manifest_reason_for_location() {
        assert!(!info_plist(&application(), None).contains("NSLocation"));
        let mut located = application();
        located.permissions = yckr_core::browser_api_permissions::BrowserApiPermissions::declared(
            &[String::from("geolocation"), String::from("notifications")],
            &std::collections::BTreeMap::from([
                (
                    String::from("geolocation"),
                    String::from("Shows stores & more"),
                ),
                (String::from("notifications"), String::from("Order updates")),
            ]),
        );
        let plist = info_plist(&located, None);
        for key in [
            "NSLocationUsageDescription",
            "NSLocationWhenInUseUsageDescription",
        ] {
            assert!(plist.contains(&format!(
                "<key>{key}</key><string>Shows stores &amp; more</string>"
            )));
        }
    }

    #[test]
    fn the_host_sends_the_application_state_when_the_app_or_its_window_changes() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        for (notification, state) in [
            ("NSApplication.didResignActiveNotification", "background"),
            ("NSApplication.didHideNotification", "background"),
            ("NSWindow.didMiniaturizeNotification", "background"),
            ("NSApplication.didBecomeActiveNotification", "foreground"),
            ("NSApplication.didUnhideNotification", "foreground"),
            ("NSWindow.didDeminiaturizeNotification", "foreground"),
        ] {
            assert!(
                source.contains(&format!("{notification}: \"{state}\"")),
                "{notification}"
            );
        }
        assert!(source.contains("#if os(iOS)"));
        assert!(source.contains("AppleApplicationState.shared.post()"));
        assert!(!source.contains("__NATIVE_APPLICATION_STATE__"));
    }

    #[test]
    fn the_host_publishes_companion_signals_only_as_json() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        assert!(source.contains(
            "JSONSerialization.data(withJSONObject: payload, options: [.fragmentsAllowed])"
        ));
        assert!(
            source.contains(
                "\"globalThis.__tachyonCompanionPublish(JSON.parse(\" + literal + \"))\""
            )
        );
        assert!(!source.contains("__tachyonCompanionPublish(\" + payload"));
    }

    #[test]
    fn bundle_assets_forbid_content_type_sniffing() {
        let source = catalog_swift_source("tacNativeInvoke(payload)");
        let response = source
            .split("\"Content-Type\": KwyckrAssetSchemeHandler.mimeType(file.pathExtension),")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .unwrap_or_default();
        assert!(
            response.contains("\"X-Content-Type-Options\": \"nosniff\","),
            "{response}"
        );
    }

    #[test]
    fn the_file_picker_route_answers_only_the_bundle_main_document() {
        let route = include_str!("capabilities/MacOsCapabilityRoute.swift");
        assert!(route.contains(
            "guard let url = task.request.url, url.host == \"bundle\", url.path.hasPrefix(path)"
        ));
        assert!(route.contains("$0.host == \"bundle\" }) ?? false,"));
        assert!(!route.contains("?? true"));
    }
}
