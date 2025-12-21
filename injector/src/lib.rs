use std::path::PathBuf;
use std::rc::Rc;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    System::ProcessStatus::QueryFullProcessImageNameW,
};
static NEXT_ID: AtomicU16 = AtomicU16::new(0);
use sysinfo::{ProcessExt, System, SystemExt};



pub struct Injectable {
    path: PathBuf,
    local_id: u16,
}

static NEXT_ID: AtomicU16 = AtomicU16::new(0);

impl Injectable {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let local_id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        Self {
            path: path.into(),
            local_id,
        }
    }
}

pub struct Process {
    name: String,
    pid: u16,
    local_injections: Vec<Rc<Injectable>>,
}

impl Process {

    //methods for process

    pub fn new(pid: u32) -> Option<Self> {
        // Try to get the process name
        let name = Self::process_name_from_pid(pid)?;
        // If None, the ? returns None immediately → no Process is created

        Some(Self {
            name,
            pid,
            local_injections: Vec::new(),
        })
    }


    pub fn find_processes_by_name(substring: &str) -> Vec<String> {
        let mut system = System::new_all();
        system.refresh_all();

        system
            .processes()
            .values()
            .filter_map(|(&pid, proc)| {
            if proc.name().contains(substring) {
                Some(pid as u16)  // cast to u16
            } else {
                None
            }
        })
            .collect()
    }

    //not public
    fn process_name_from_pid(pid: u32) -> Option<String> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
            if handle.is_invalid() { return None; }

            let mut buffer = vec![0u16; 1024];
            let mut size = buffer.len() as u32;
            let success = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size);
             CloseHandle(handle);

            if !success.as_bool() { return None; }

            buffer.truncate(size as usize);
            Some(String::from_utf16_lossy(&buffer))
        }
}
}

