/// Moves the probability of each position to the positions around it.
///
/// `weights` has an odd length, and its center is the share that stays. The probability that would
/// leave the ends is lost.
pub fn convolve(state: &[f64], weights: &[f64]) -> Vec<f64> {
    let reach = weights.len() / 2;
    let mut moved = vec![0.0; state.len() + 2 * reach];
    for (position, probability) in state.iter().enumerate() {
        for (target, weight) in moved[position..].iter_mut().zip(weights) {
            *target += probability * weight;
        }
    }
    moved[reach..][..state.len()].to_vec()
}
