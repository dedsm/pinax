const HUNDREDTHS_LOST: f64 = 2.0;

pub fn is_as_much_as(of_the_kernel_s: f64, counted: f64) -> bool {
    (of_the_kernel_s * 100.0).round() + HUNDREDTHS_LOST > counted * 100.0
}
