pub fn sum(a: u8, b: u8) -> u8 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_sum_two_numbers() {
        assert_eq!(42, sum(21, 21));
    }
}
