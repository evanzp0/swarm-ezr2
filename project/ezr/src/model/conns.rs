#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnActivity {
    Connecting,
    Receiving,
    Retrying(String),
}
