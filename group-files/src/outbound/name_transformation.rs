use std::path::Path;

use crate::contacts::NameTransformation;

pub struct DefaultNameTransformation;

impl NameTransformation for DefaultNameTransformation {
    fn transform(name: String) -> String {
        let path = Path::new(&name);

        let stem_os = path.file_stem().unwrap_or_default();
        let stem = stem_os.to_string_lossy();

        let ext = path
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();

        // Ищем паттерн вида " (число)" в конце stem
        if let Some(open_paren) = stem.rfind(" (") {
            let close_paren = stem.len() - 1;
            if stem.as_bytes()[close_paren] == b')' {
                let num_part = &stem[open_paren + 2..close_paren];
                if let Ok(num) = num_part.parse::<u32>() {
                    let new_num = num.saturating_add(1);
                    let prefix = &stem[..open_paren];
                    return format!("{} ({}){}", prefix, new_num, ext);
                }
            }
        }

        // Если числа в скобках не нашли → добавляем (1)
        format!("{} (1){}", stem.trim_end(), ext)
    }
}
