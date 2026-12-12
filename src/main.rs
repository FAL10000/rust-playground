fn main() {
    let samples = [120, 45, 30, 90, 60, 75];
    let threshold = 60;

    let result = count_above_threshold(&samples, threshold);

    println!("Count: {result}");
}

fn count_above_threshold(samples: &[i32], threshold: i32) -> usize {
    samples.iter().filter(|&&x| x > threshold).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_check() {
        assert_eq!(count_above_threshold(&[120, 45, 90, 60, 75], 60), 3);
    }
}
