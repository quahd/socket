use crate::define::ErrorMess;
use windows::Win32::{Networking::WinSock::*};
use std::{net::Ipv4Addr};
mod define;
use std::thread;
use rand::Rng;


fn main() -> Result<(), ErrorMess> {
    init_socket()?;
    Ok(())
}
pub fn init_socket() -> Result< (), ErrorMess> {
    let mut wsa_data = WSADATA::default();
    let i_result = unsafe { WSAStartup(0x0202, &mut wsa_data) };
    if i_result != 0 {
        let code = unsafe {WSAGetLastError().0};
        unsafe {WSACleanup()};
        return Err(ErrorMess::WsaError(i_result))
    }
    let sock: SOCKET = match unsafe { socket(2, WINSOCK_SOCKET_TYPE(2), 17) } 
    {
        Ok(socket) => socket,
        Err(_e) => {
            let code = unsafe { WSAGetLastError().0 };
            unsafe {WSACleanup()};
            return Err(ErrorMess::WsaError(code))
        }
    };
    println!("xong khởi tạo socket");
    let ip = Ipv4Addr::new(127, 0, 0, 1);
    let ip_u32 = u32::from(ip).to_be();  //địa chỉ và cổng luôn lưu theo chuẩn big-endian.

    let server_addr: SOCKADDR_IN = SOCKADDR_IN {
        sin_family: AF_INET,
        sin_port: unsafe {htons(9999)},
        sin_addr:  IN_ADDR { S_un: IN_ADDR_0 {S_addr: ip_u32} },
        sin_zero: [0; 8],
    };
    let mut rng = rand::thread_rng();      // tạo bộ sinh random mặc định
    let n:i32 = rng.gen_range(1..=10);
    let m  = n.to_string();
    let mut str = String::from("hello server, Iam Client number ");
    str.push_str(&m);
    let mut buf: &[u8] = str.as_bytes();

    let mut i_result = unsafe {sendto(sock, 
                                            buf, 
                                            0, 
                                            &server_addr as *const SOCKADDR_IN as *const SOCKADDR, 
                                            std::mem::size_of::<SOCKADDR_IN>() as i32)};
    if i_result == SOCKET_ERROR {
        let code = unsafe {WSAGetLastError().0};
        unsafe { closesocket(sock) }; 
        unsafe { WSACleanup() };
        return Err(ErrorMess::WsaError(code))
    }
    i_result = unsafe {closesocket(sock)};
    if i_result == SOCKET_ERROR {
        let code = unsafe {WSAGetLastError().0};
        unsafe { closesocket(sock) }; 
        unsafe { WSACleanup() };
        return Err(ErrorMess::WsaError(code))
    }
    unsafe { WSACleanup() };
    Ok(())
}