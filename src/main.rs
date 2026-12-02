use std::io::{self, Write};

/// Physically grounded S11 Return-Loss (dB) model of a hidden RLC resonance.
#[derive(Debug, Clone, Copy)]
pub struct HiddenTarget {
    pub center_mhz: f64,
    pub q_factor: f64,
    pub depth: f64,
}

impl HiddenTarget {
    pub fn from_seed(seed: u64) -> Self {
        let mut x = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        x ^= x >> 33;
        let frac = ((x & 0xFFFF) as f64) / 65535.0;
        Self {
            center_mhz: 410.0 + frac * 490.0, // 410..900 MHz
            q_factor: 32.0,
            depth: 0.94,
        }
    }

    pub fn return_loss_db(&self, freq_mhz: f64) -> f64 {
        let detune = 2.0 * self.q_factor * (freq_mhz - self.center_mhz) / self.center_mhz;
        let denom = 1.0 + detune * detune;
        let nr = 1.0 - self.depth / denom;
        let ni = self.depth * detune / denom;
        let mag = (0.88 * (nr * nr + ni * ni).sqrt()).max(1e-6);
        -20.0 * mag.log10()
    }

    pub fn sweep_band(&self, start_mhz: f64, stop_mhz: f64, points: usize) -> (f64, f64) {
        let pts = points.max(2);
        let step = (stop_mhz - start_mhz) / ((pts - 1) as f64);
        let mut best_f = start_mhz;
        let mut best_rl = 0.0f64;
        for i in 0..pts {
            let f = start_mhz + (i as f64) * step;
            let rl = self.return_loss_db(f);
            if rl > best_rl {
                best_rl = rl;
                best_f = f;
            }
        }
        (best_f, best_rl)
    }
}

fn main() {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(42);
    let target = HiddenTarget::from_seed(seed);
    let mut budget = 10usize;

    println!("=== SIGNAL-HUNTER (RF VNA Resonance Game) ===");
    println!("Find the hidden antenna resonance in [400.0 .. 920.0 MHz] within {budget} sweeps!");
    println!("Commands: `sweep <start_mhz> <stop_mhz>` | `lock <freq_mhz>` | `quit`\n");

    let stdin = io::stdin();
    let mut line = String::new();
    while budget > 0 {
        print!("[budget={budget}] > ");
        let _ = io::stdout().flush();
        line.clear();
        if stdin.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["quit"] | ["q"] => break,
            ["sweep", a, b] => {
                if let (Ok(s), Ok(e)) = (a.parse::<f64>(), b.parse::<f64>()) {
                    if s < e && s >= 400.0 && e <= 920.0 {
                        budget -= 1;
                        let (bf, brl) = target.sweep_band(s, e, 25);
                        println!("  Peak in [{s:.1}..{e:.1} MHz]: f={bf:.2} MHz  RL={brl:.2} dB");
                    } else {
                        println!("  Invalid band (must satisfy 400 <= start < stop <= 920).");
                    }
                }
            }
            ["lock", f] => {
                if let Ok(guess) = f.parse::<f64>() {
                    let err = (guess - target.center_mhz).abs();
                    if err <= 2.0 {
                        println!("  LOCKED! Target was {:.2} MHz (err={err:.2} MHz, remaining budget={budget}).", target.center_mhz);
                    } else {
                        println!(
                            "  MISS! Target was {:.2} MHz (err={err:.2} MHz).",
                            target.center_mhz
                        );
                    }
                    return;
                }
            }
            _ => println!("  Usage: sweep 400 650 | lock 433.9 | quit"),
        }
    }
    println!(
        "Out of budget! Hidden resonance was at {:.2} MHz.",
        target.center_mhz
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_search_sweep_locates_hidden_resonance() {
        let t = HiddenTarget::from_seed(1337);
        let mut lo = 400.0;
        let mut hi = 920.0;
        for _ in 0..8 {
            let (bf, _) = t.sweep_band(lo, hi, 25);
            let span = (hi - lo) * 0.25;
            lo = (bf - span).max(400.0);
            hi = (bf + span).min(920.0);
        }
        let (final_f, final_rl) = t.sweep_band(lo, hi, 25);
        assert!((final_f - t.center_mhz).abs() < 1.0);
        assert!(final_rl > 20.0);
    }

    #[test]
    fn target_from_seed_is_deterministic() {
        let a = HiddenTarget::from_seed(42);
        let b = HiddenTarget::from_seed(42);
        assert_eq!(a.center_mhz, b.center_mhz);
    }

    #[test]
    fn target_center_always_within_band_410_to_900_mhz() {
        for seed in 0..200u64 {
            let t = HiddenTarget::from_seed(seed);
            assert!((410.0..=900.0).contains(&t.center_mhz));
        }
    }

    #[test]
    fn return_loss_peaks_at_exact_center_frequency() {
        let t = HiddenTarget {
            center_mhz: 433.92,
            q_factor: 32.0,
            depth: 0.94,
        };
        let at_center = t.return_loss_db(433.92);
        let off_low = t.return_loss_db(420.0);
        let off_high = t.return_loss_db(450.0);
        assert!(at_center > 24.0);
        assert!(at_center > off_low + 15.0);
        assert!(at_center > off_high + 15.0);
    }

    #[test]
    fn far_off_resonance_has_low_return_loss() {
        let t = HiddenTarget {
            center_mhz: 433.92,
            q_factor: 32.0,
            depth: 0.94,
        };
        assert!(t.return_loss_db(868.0) < 2.0);
    }

    #[test]
    fn sweep_band_handles_minimum_point_count() {
        let t = HiddenTarget {
            center_mhz: 500.0,
            q_factor: 32.0,
            depth: 0.94,
        };
        let (f, rl) = t.sweep_band(490.0, 510.0, 1); // clamped to 2 points
        assert!(f == 490.0 || f == 510.0);
        assert!(rl > 0.0);
    }

    #[test]
    fn fine_sweep_improves_or_matches_coarse_peak() {
        let t = HiddenTarget {
            center_mhz: 712.4,
            q_factor: 32.0,
            depth: 0.94,
        };
        let (f_coarse, rl_coarse) = t.sweep_band(400.0, 920.0, 25);
        let (f_fine, rl_fine) = t.sweep_band(f_coarse - 25.0, f_coarse + 25.0, 51);
        assert!(rl_fine >= rl_coarse);
        assert!((f_fine - 712.4).abs() < 1.5);
    }

    #[test]
    fn return_loss_is_always_finite_and_positive() {
        let t = HiddenTarget {
            center_mhz: 600.0,
            q_factor: 32.0,
            depth: 0.999999,
        };
        for f in [400.0, 599.9, 600.0, 600.1, 920.0] {
            let rl = t.return_loss_db(f);
            assert!(rl.is_finite() && rl > 0.0);
        }
    }

    #[test]
    fn higher_q_produces_narrower_notch() {
        let wide = HiddenTarget {
            center_mhz: 500.0,
            q_factor: 10.0,
            depth: 0.94,
        };
        let narrow = HiddenTarget {
            center_mhz: 500.0,
            q_factor: 60.0,
            depth: 0.94,
        };
        assert!(wide.return_loss_db(515.0) > narrow.return_loss_db(515.0));
    }

    #[test]
    fn different_seeds_produce_distinct_targets() {
        let a = HiddenTarget::from_seed(1);
        let b = HiddenTarget::from_seed(2);
        assert!((a.center_mhz - b.center_mhz).abs() > 1e-3);
    }
}
