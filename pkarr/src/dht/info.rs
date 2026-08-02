use std::net::SocketAddrV4;

#[derive(Clone, Copy, Debug)]
pub struct DhtInfo {
    local_addr: SocketAddrV4,
    public_address: Option<SocketAddrV4>,
    firewalled: bool,
    dht_size_estimate: (usize, f64),
}

impl DhtInfo {
    pub(crate) fn new(
        local_addr: SocketAddrV4,
        public_address: Option<SocketAddrV4>,
        firewalled: bool,
        dht_size_estimate: (usize, f64),
    ) -> Self { panic!("STUB: not implemented") }

    pub fn local_addr(&self) -> SocketAddrV4 { panic!("STUB: not implemented") }

    pub fn public_address(&self) -> Option<SocketAddrV4> { panic!("STUB: not implemented") }

    pub fn firewalled(&self) -> bool { panic!("STUB: not implemented") }

    pub fn dht_size_estimate(&self) -> (usize, f64) { panic!("STUB: not implemented") }
}
