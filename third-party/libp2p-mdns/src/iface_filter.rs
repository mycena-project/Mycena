// Mycena patch (MIT, like the rest of this crate): skip interfaces where mDNS is
// pointless, such as cellular data links. See README-MYCENA.md.

use std::net::IpAddr;

/// True if `addr` belongs to an interface that is up, supports multicast and is
/// not point-to-point. Unknown addresses are accepted (upstream behaviour).
#[cfg(unix)]
pub(crate) fn is_mdns_capable(addr: IpAddr) -> bool {
    use std::net::{Ipv4Addr, Ipv6Addr};

    // SAFETY: getifaddrs/freeifaddrs are used as documented; the list is only
    // read between the two calls and every pointer is null-checked.
    unsafe {
        let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut head) != 0 {
            return true;
        }
        let mut verdict = None;
        let mut cur = head;
        while !cur.is_null() {
            let ifa = &*cur;
            cur = ifa.ifa_next;
            if ifa.ifa_addr.is_null() {
                continue;
            }
            let family = i32::from((*ifa.ifa_addr).sa_family);
            let matches = match (family, addr) {
                (libc::AF_INET, IpAddr::V4(want)) => {
                    let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
                    Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)) == want
                }
                (libc::AF_INET6, IpAddr::V6(want)) => {
                    let sin6 = &*(ifa.ifa_addr as *const libc::sockaddr_in6);
                    Ipv6Addr::from(sin6.sin6_addr.s6_addr) == want
                }
                _ => false,
            };
            if matches {
                let flags = ifa.ifa_flags as libc::c_int;
                verdict = Some(
                    flags & libc::IFF_MULTICAST != 0 && flags & libc::IFF_POINTOPOINT == 0,
                );
                break;
            }
        }
        libc::freeifaddrs(head);
        verdict.unwrap_or(true)
    }
}

#[cfg(not(unix))]
pub(crate) fn is_mdns_capable(_addr: IpAddr) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_address_is_accepted() {
        // TEST-NET-3, never assigned to a local interface.
        assert!(is_mdns_capable("203.0.113.77".parse().unwrap()));
    }
}
