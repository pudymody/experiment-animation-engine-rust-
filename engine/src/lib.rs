pub mod animation;
pub mod colors;
pub mod player;
pub mod scene;
pub mod types;
pub mod widgets;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
