use std::io::{self, Read, Write};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::FromRawHandle;

use windows::Win32::Foundation::*;
use windows::Win32::System::Pipes::*;
use windows::Win32::Storage::FileSystem::*;

/// Represents the allowed mode for the pipe
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PipeMode {
    Read,
    Write,
    Duplex,
}

/// Convert Rust string to Windows wide string (UTF-16 null-terminated)
fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

/// Role of the channel
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    Server,
    Client,
}

/// IPC channel struct
pub struct IPCchannel {
    name: String,
    role: Role,
    mode: PipeMode,
    handle: Option<HANDLE>,  // OS handle
    stream: Option<std::fs::File>,
}

impl IPCchannel {
    /// Server constructor: creates the pipe immediately with the given mode
    pub fn new(name: impl Into<String>, mode: PipeMode) -> io::Result<Self> {
        let name = name.into();
        let full_name = format!(r"\\.\pipe\{}", name);
        let wide_name = to_wide(&full_name);

        // map PipeMode to Windows access flags
        let access = match mode {
            PipeMode::Read => PIPE_ACCESS_INBOUND,
            PipeMode::Write => PIPE_ACCESS_OUTBOUND,
            PipeMode::Duplex => PIPE_ACCESS_DUPLEX,
        };

        let handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(wide_name.as_ptr()),
                access,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                1,
                4096,
                4096,
                0,
                None,
            )
        };

        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }

        Ok(Self {
            name,
            role: Role::Server,
            mode,
            handle: Some(handle),
            stream: None,
        })
    }

    /// Client constructor: attaches to existing pipe, checks mode automatically
    pub fn attach(name: impl Into<String>, mode: PipeMode) -> io::Result<Self> {
        let name = name.into();
        let full_name = format!(r"\\.\pipe\{}", name);
        let wide_name = to_wide(&full_name);

        let access = match mode {
            PipeMode::Read => FILE_GENERIC_READ,
            PipeMode::Write => FILE_GENERIC_WRITE,
            PipeMode::Duplex => FILE_GENERIC_READ | FILE_GENERIC_WRITE,
        };

        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide_name.as_ptr()),
                access,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        };

        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }

        Ok(Self {
            name,
            role: Role::Client,
            mode,
            handle: Some(handle),
            stream: None,
        })
    }

    /// Connect: purely converts stored handle into Rust File
    pub fn connect(&mut self) -> io::Result<()> {
        if self.stream.is_some() {
            return Ok(()); // already connected
        }

        let handle = self.handle.ok_or_else(|| io::Error::new(io::ErrorKind::Other, "No handle available"))?;
        let file = unsafe { std::fs::File::from_raw_handle(handle.0 as _) };
        self.stream = Some(file);
        self.handle = None;
        Ok(())
    }

    /// Send a UTF-8 line
    pub fn send(&mut self, msg: &str) -> io::Result<()> {
        match self.mode {
            PipeMode::Write | PipeMode::Duplex => {},
            PipeMode::Read => return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Cannot write on read-only pipe")),
        }

        let stream = self.stream.as_mut().ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "Pipe not connected"))?;
        stream.write_all(msg.as_bytes())?;
        stream.write_all(b"\n")?;
        stream.flush()
    }

    /// Request (currently same as send)
    pub fn request(&mut self, msg: &str) -> io::Result<String> {
        if self.mode != PipeMode::Duplex {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Request requires duplex pipe"));
        }
        self.send(msg)?;
        return self.read_line();
    }

    /// Require (currently same as send)
    pub fn require(&mut self, msg: &str) -> io::Result<()> {
        match self.mode {
            PipeMode::Write | PipeMode::Duplex => self.send(msg),
            PipeMode::Read => Err(io::Error::new(io::ErrorKind::PermissionDenied, "Require requires write or duplex pipe")),
        }
    }

    /// Read a UTF-8 line
    pub fn read_line(&mut self) -> io::Result<String> {
        let stream = self.stream.as_mut().ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "Pipe not connected"))?;
        let mut buffer = Vec::new();
        loop {
            let mut byte = [0u8];
            stream.read_exact(&mut byte)?;
            if byte[0] == b'\n' { break; }
            buffer.push(byte[0]);
        }
        Ok(String::from_utf8_lossy(&buffer).to_string())
    }

    /// Find existing pipes by substring
    pub fn find(query: &str) -> io::Result<Vec<String>> {
        let search = to_wide(r"\\.\pipe\*");
        let mut results = Vec::new();

        unsafe {
            let mut find_data = std::mem::zeroed::<WIN32_FIND_DATAW>();
            let handle = FindFirstFileW(PCWSTR(search.as_ptr()), &mut find_data);
            if handle == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }

            loop {
                let name = String::from_utf16_lossy(&find_data.cFileName.iter().take_while(|&&c| c != 0).collect::<Vec<_>>());
                if name.contains(query) {
                    results.push(name);
                }
                if !FindNextFileW(handle, &mut find_data).as_bool() {
                    break;
                }
            }
            FindClose(handle);
        }

        Ok(results)
    }
}
