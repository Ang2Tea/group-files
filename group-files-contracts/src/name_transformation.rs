pub trait NameTransformation {
    /// name - исходное имя, num - номер попытки, начиная с 1
    fn transform(&self, name: &str, num: u32) -> String;
}
