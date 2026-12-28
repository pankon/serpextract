pub trait ToQuery {
    fn to_query(&mut self) -> String;
}