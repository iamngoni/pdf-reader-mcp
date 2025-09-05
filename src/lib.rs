use std::env;
use zed_extension_api::{self as zed, npm_install_package, ContextServerId, Project, Result};

struct PdfReaderMcpExtension;

impl zed::Extension for PdfReaderMcpExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<zed::Command> {
        // Ensure Node.js dependencies are installed
        let node_modules_dir = std::env::current_dir().unwrap().join("node_modules");
        if !node_modules_dir.exists() {
            npm_install_package("@modelcontextprotocol/sdk", "^1.17.5")?;
            npm_install_package("pdf-lib", "^1.17.1")?;
            npm_install_package("pdfjs-dist", "^5.4.149")?;
        }

        // Get the server script path
        let server_script = std::env::current_dir()
            .unwrap()
            .join("js")
            .join("server.js");

        if !server_script.exists() {
            return Err("PDF reader server script not found at js/server.js".into());
        }

        let node_path = zed_ext::sanitize_windows_path(zed::node_binary_path()?.into());
        let server_path = zed_ext::sanitize_windows_path(env::current_dir().unwrap())
            .join(server_script)
            .to_string_lossy()
            .to_string();

        // Use cross-platform Node.js binary path
        Ok(zed::Command {
            command: node_path.to_string_lossy().to_string(),
            args: vec![server_path],
            env: vec![],
        })
    }
}

zed::register_extension!(PdfReaderMcpExtension);

mod zed_ext {
    /// Sanitizes the given path to remove the leading `/` on Windows.
    ///
    /// On macOS and Linux this is a no-op.
    ///
    /// This is a workaround for https://github.com/bytecodealliance/wasmtime/issues/10415.
    pub fn sanitize_windows_path(path: std::path::PathBuf) -> std::path::PathBuf {
        use zed_extension_api::{current_platform, Os};

        let (os, _arch) = current_platform();
        match os {
            Os::Mac | Os::Linux => path,
            Os::Windows => path
                .to_string_lossy()
                .to_string()
                .trim_start_matches('/')
                .into(),
        }
    }
}
