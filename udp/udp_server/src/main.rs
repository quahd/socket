use crate::define::ErrorMess;
use windows::Win32::{Networking::WinSock::*};
use std::{mem::zeroed, net::Ipv4Addr};
mod define;
use std::thread;
use std::sync::Arc;
fn main() -> Result<(), ErrorMess> {
    let sock:Arc<SOCKET> = Arc::new(init_socket()?);
    let server_addr: SOCKADDR_IN = create_server_addr();
    bind_socket(*sock, server_addr)?;
    let handles = thread::spawn(move || -> Result<(), ErrorMess> {
        let sock_clone =  sock.clone();
        loop {
            receive_mess(*sock_clone)?;
        }
        Ok(())
    });
    if let Err(e) = handles.join().unwrap() {
            eprintln!("Thread error: {:?}", e);
    }
    Ok(())
}
pub fn init_socket() -> Result< (SOCKET), ErrorMess> {
    let mut wsa_data = WSADATA::default();
    let i_result = unsafe { WSAStartup(0x0202, &mut wsa_data) };
    if i_result != 0 {
        unsafe {WSACleanup()};
        return Err(ErrorMess::WsaError(i_result))
    }
    let sock = match unsafe { socket(2, WINSOCK_SOCKET_TYPE(2), 17) } {
        Ok(socket) => socket,
        Err(_e) => {
            let code = unsafe { WSAGetLastError().0 };
            return Err(ErrorMess::WsaError(code))
        }
    };
    Ok(sock)
}
pub fn create_server_addr() -> SOCKADDR_IN {
    let ip = Ipv4Addr::new(127, 0, 0, 1);
    let ip_u32 = u32::from(ip).to_be();  //địa chỉ và cổng luôn lưu theo chuẩn big-endian.
    let server_addr: SOCKADDR_IN = SOCKADDR_IN {
        sin_family: AF_INET,
        sin_port: unsafe {htons(9999)},
        // struct của in_addr gồm 3 union tương ứng 3 cách đọc vùng bộ nhớ 
        // S_addr là đọc theo u32
        sin_addr:  IN_ADDR { S_un: IN_ADDR_0 {S_addr: ip_u32} },
        sin_zero: [0; 8],
    };
    server_addr
}
pub fn bind_socket(sock: SOCKET, server_addr: SOCKADDR_IN) -> Result <(), ErrorMess>{
    // tham số name là con trỏ tới *const SOCKADDR, mà hiện tại socket đang dùng struct SOCKADD_IN
    // cần cast sang 
    let mut i_result = unsafe {
        bind(sock, 
                &server_addr as *const SOCKADDR_IN as *const SOCKADDR,  
                std::mem::size_of::<SOCKADDR_IN>() as i32,
        )
    };
    if i_result == SOCKET_ERROR {
        unsafe { WSACleanup() };
        let code: i32 = unsafe {  WSAGetLastError().0 };
        return Err(ErrorMess::WsaError(code))
    }
    Ok(())
}
pub fn receive_mess (sock: SOCKET) ->  Result <(), ErrorMess>{
    loop{
        let mut i_result =1;
        let mut sender_address :SOCKADDR_IN = unsafe{zeroed()};
        let mut buf:[u8; 1024] = [0u8; 1024];
        let mut len_sender_address  = std::mem::size_of::<SOCKADDR_IN>() as i32;
        i_result = unsafe { recvfrom(sock, 
                                        &mut buf, 
                                        0, 
                                        Some(&mut sender_address as *mut SOCKADDR_IN as *mut SOCKADDR), 
                                        Some(&mut len_sender_address))};
        if i_result == SOCKET_ERROR {
            unsafe { WSACleanup() };
            let code = unsafe {WSAGetLastError().0};
            return Err(ErrorMess::WsaError(code))
        }
        let lpbuffer_read = String::from_utf8_lossy(&buf).to_string();
        println!("{}",lpbuffer_read);
    }
    Ok(())
}
pub fn finish_socket (sock: SOCKET) -> Result<(), ErrorMess> {
    let i_result = unsafe {closesocket(sock)};
    if i_result == SOCKET_ERROR {
        unsafe { WSACleanup() };
        let code = unsafe {WSAGetLastError().0};
        return Err(ErrorMess::WsaError(code))
    }
    unsafe { WSACleanup() };
    Ok(())
}