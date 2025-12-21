use common::ipc::Pipe;
use common::config::Config;
use injlib::Process;

fn main() {
    let pids = Process::find_processes_by_name("explorer");
    for pid in pids {
        println!("PID: {}", pid);
    }
    println!("hi")
}
