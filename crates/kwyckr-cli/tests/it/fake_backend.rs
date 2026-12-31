use std::error::Error;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use yckr_contracts::{ProductIdentity, ProductName, ProductState};
use yckr_serve::backend_record::BackendRecord;
use yckr_serve::backend_secret::BackendSecret;
use yckr_serve::backend_status::BackendStatus;
use yckr_serve::key_file::KeyFile;
use yckr_serve::rendezvous_folder::RendezvousFolder;
use yckr_serve::status_route::StatusRoute;

pub(crate) struct FakeBackend;

impl FakeBackend {
    pub(crate) const VERSION: &'static str = yckr_contracts::PRODUCT_VERSION;
    pub(crate) const ROOT_VARIABLE: &'static str = "KWYCKR_TEST_FAKE_BACKEND_ROOT";
    pub(crate) const KEY_FILE_VARIABLE: &'static str = "KWYCKR_TEST_FAKE_BACKEND_KEY_FILE";
    pub(crate) const REFUSE_VARIABLE: &'static str = "KWYCKR_TEST_FAKE_BACKEND_REFUSE";
    pub(crate) const KEY_FILE_FLAG: &'static str = "--key-file";
    pub(crate) const REFUSE_FLAG: &'static str = "--refuse";
    const ENTRY: &'static str = "fake_backend::serve_as_the_fake_backend";
    const ENTRY_FLAGS: [&'static str; 4] =
        ["--exact", "--ignored", "--nocapture", "--test-threads=1"];
    const LOOPBACK: &'static str = "127.0.0.1:0";
    const ITEMS_PATH: &'static str = "/items";
    const ITEMS_BODY: &'static str = "[\"ok\"]";
    pub(crate) const ECHO_PATH: &'static str = "/items?echo-head";
    const JSON: &'static str = "application/json";
    const TEXT: &'static str = "text/plain";
    const SECRET_HEADER_START: &'static str = "x-yckr-backend-secret:";
    const CONTENT_LENGTH_START: &'static str = "content-length:";
    const OK: &'static str = "200 OK";
    const UNAUTHORIZED: &'static str = "401 Unauthorized";
    const NOT_FOUND: &'static str = "404 Not Found";
    const UNAVAILABLE: &'static str = "503 Service Unavailable";

    pub(crate) fn command(root: &Path, arguments: &[&str]) -> Result<Command, Box<dyn Error>> {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .arg(Self::ENTRY)
            .args(Self::ENTRY_FLAGS)
            .env(Self::ROOT_VARIABLE, root)
            .env_remove(Self::KEY_FILE_VARIABLE)
            .env_remove(Self::REFUSE_VARIABLE);
        Self::pass_arguments(&mut command, arguments)?;
        Ok(command)
    }

    fn pass_arguments(command: &mut Command, arguments: &[&str]) -> Result<(), Box<dyn Error>> {
        let mut rest = arguments.iter();
        while let Some(argument) = rest.next() {
            match *argument {
                Self::KEY_FILE_FLAG => {
                    let path = rest.next().ok_or("--key-file needs a path")?;
                    command.env(Self::KEY_FILE_VARIABLE, path);
                }
                Self::REFUSE_FLAG => {
                    command.env(Self::REFUSE_VARIABLE, "1");
                }
                other => return Err(format!("the fake backend does not know {other}").into()),
            }
        }
        Ok(())
    }

    fn serve(root: &Path) -> Result<(), Box<dyn Error>> {
        let secret = Self::secret()?;
        let refuse = std::env::var_os(Self::REFUSE_VARIABLE).is_some();
        let listener = TcpListener::bind(Self::LOOPBACK)?;
        let address = listener.local_addr()?;
        let identity = Self::identity();
        let record = BackendRecord::new(&identity, address.to_string(), &secret);
        record.write(&RendezvousFolder::for_project(root)?)?;
        let expected = secret.text().to_owned();
        std::thread::spawn(move || Self::accept(&listener, &expected, refuse));
        Self::first_answer(address, secret.text())?;
        let mut stdout = std::io::stdout();
        writeln!(
            stdout,
            "yckr: kyckr {} ready at http://{address}/",
            Self::VERSION
        )?;
        stdout.flush()?;
        Self::wait_for_stop()?;
        BackendRecord::remove(&RendezvousFolder::for_project(root)?)?;
        std::process::exit(0)
    }

    fn first_answer(address: SocketAddr, secret: &str) -> Result<(), Box<dyn Error>> {
        let mut stream = TcpStream::connect(address)?;
        write!(
            stream,
            "GET {} HTTP/1.1\r\n{} {secret}\r\n\r\n",
            StatusRoute::PATH,
            Self::SECRET_HEADER_START
        )?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        Ok(())
    }

    fn accept(listener: &TcpListener, expected: &str, refuse: bool) {
        for stream in listener.incoming().map_while(Result::ok) {
            let expected = expected.to_owned();
            std::thread::spawn(move || {
                let _answered = Self::answer(stream, &expected, refuse);
            });
        }
    }

    fn wait_for_stop() -> Result<(), Box<dyn Error>> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async {
            let mut terminate =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
            let mut interrupt =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
            tokio::select! {
                _ = terminate.recv() => {}
                _ = interrupt.recv() => {}
            }
            Ok::<(), std::io::Error>(())
        })?;
        Ok(())
    }

    fn secret() -> Result<BackendSecret, Box<dyn Error>> {
        match std::env::var_os(Self::KEY_FILE_VARIABLE) {
            Some(path) => Ok(KeyFile::read(Path::new(&path))?),
            None => Ok(BackendSecret::fresh().map_err(|_| "no fresh secret")?),
        }
    }

    fn identity() -> ProductIdentity {
        ProductIdentity {
            name: ProductName::Kyckr,
            version: Self::VERSION.to_owned(),
            commit: None,
        }
    }

    fn answer(stream: TcpStream, expected: &str, refuse: bool) -> Result<(), Box<dyn Error>> {
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut request_line = Vec::new();
        reader.read_until(b'\n', &mut request_line)?;
        let head = Self::read_head(&mut reader)?;
        let mut body = vec![0_u8; head.length];
        reader.read_exact(&mut body)?;
        let request_line = String::from_utf8_lossy(&request_line);
        let path = request_line.split_whitespace().nth(1).unwrap_or_default();
        let signed = head.secret.as_deref() == Some(expected);
        let (status, kind, text) = Self::reply(path, signed, refuse, head.raw)?;
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            text.len()
        )?;
        stream.write_all(&text)?;
        stream.flush()?;
        Ok(())
    }

    fn read_head(reader: &mut BufReader<TcpStream>) -> Result<FakeHead, Box<dyn Error>> {
        let mut head = FakeHead::default();
        loop {
            let mut raw_line = Vec::new();
            reader.read_until(b'\n', &mut raw_line)?;
            head.raw.extend_from_slice(&raw_line);
            let text = String::from_utf8_lossy(&raw_line);
            let line = text.trim_end();
            if line.is_empty() {
                return Ok(head);
            }
            if let Some(value) = Self::value_after(line, Self::SECRET_HEADER_START) {
                head.secret = Some(value.trim().to_owned());
            } else if let Some(value) = Self::value_after(line, Self::CONTENT_LENGTH_START) {
                head.length = value.trim().parse()?;
            }
        }
    }

    fn value_after<'line>(line: &'line str, start: &str) -> Option<&'line str> {
        let head = line.get(..start.len())?;
        head.eq_ignore_ascii_case(start)
            .then(|| line.get(start.len()..))
            .flatten()
    }

    fn reply(
        path: &str,
        signed: bool,
        refuse: bool,
        head: Vec<u8>,
    ) -> Result<(&'static str, &'static str, Vec<u8>), Box<dyn Error>> {
        if !signed {
            return Ok((Self::UNAUTHORIZED, Self::TEXT, Vec::new()));
        }
        if refuse {
            return Ok((Self::UNAVAILABLE, Self::TEXT, Vec::new()));
        }
        if StatusRoute::is_path(path) {
            return Ok((Self::OK, Self::JSON, Self::status()?.into_bytes()));
        }
        if path == Self::ITEMS_PATH {
            return Ok((Self::OK, Self::JSON, Self::ITEMS_BODY.as_bytes().to_vec()));
        }
        if path == Self::ECHO_PATH {
            return Ok((Self::OK, Self::TEXT, head));
        }
        Ok((Self::NOT_FOUND, Self::TEXT, Vec::new()))
    }

    fn status() -> Result<String, Box<dyn Error>> {
        let status = BackendStatus {
            product: ProductName::Kyckr,
            version: Self::VERSION.to_owned(),
            commit: None,
            state: ProductState::Serving,
            since_ms: 0,
        };
        Ok(serde_json::to_string(&status)?)
    }
}

#[test]
#[ignore = "the entry of the fake backend: the link tests start it as a child process"]
fn serve_as_the_fake_backend() -> Result<(), Box<dyn Error>> {
    match std::env::var_os(FakeBackend::ROOT_VARIABLE) {
        Some(root) => FakeBackend::serve(Path::new(&root)),
        None => Ok(()),
    }
}

#[derive(Default)]
struct FakeHead {
    secret: Option<String>,
    length: usize,
    raw: Vec<u8>,
}
