use crate::models::AppSettings;

/// Calculates the overall score using a hybrid formula:
/// Overall = (Personal * w_personal + ChatGPT * w_chatgpt) / active_weights
pub fn calculate_overall_score(
    personal: Option<f64>,
    chatgpt: Option<f64>,
    settings: &AppSettings,
) -> Option<f64> {
    match (personal, chatgpt) {
        (Some(p), Some(c)) => {
            let wp = settings.personal_score_weight;
            let wc = settings.chatgpt_score_weight;
            let total_w = wp + wc;
            if total_w > 0.0 {
                Some(((p * wp + c * wc) / total_w * 100.0).round() / 100.0)
            } else {
                Some(p)
            }
        }
        (Some(p), None) => Some((p * 100.0).round() / 100.0),
        (None, Some(c)) => Some((c * 100.0).round() / 100.0),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hybrid_scoring() {
        let settings = AppSettings {
            personal_score_weight: 0.5,
            chatgpt_score_weight: 0.5,
        };
        let score = calculate_overall_score(Some(4.0), Some(5.0), &settings);
        assert_eq!(score, Some(4.5));
    }

    #[test]
    fn test_single_score() {
        let settings = AppSettings::default();
        assert_eq!(calculate_overall_score(Some(4.0), None, &settings), Some(4.0));
        assert_eq!(calculate_overall_score(None, Some(3.0), &settings), Some(3.0));
        assert_eq!(calculate_overall_score(None, None, &settings), None);
    }
}
