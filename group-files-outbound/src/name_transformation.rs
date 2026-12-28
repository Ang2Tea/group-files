use std::path::Path;

use group_files_contracts::name_transformation::NameTransformation;

#[derive(Debug, Clone)]
pub struct TemplateNameTransformation {
    template: String,
}

impl TemplateNameTransformation {
    /// None, если шаблон пустой или содержит разделители пути
    pub fn new(template: impl Into<String>) -> Option<Self> {
        let template = template.into();
        let valid = !template.is_empty() && !template.contains(['/', '\\']);

        valid.then_some(Self { template })
    }

    fn render(template: &str, values: &[(&str, &str)]) -> String {
        let mut result = String::new();
        let mut rest = template;

        // один проход: скобки в самом имени файла не подставляются повторно
        while let Some(start) = rest.find('{') {
            result.push_str(&rest[..start]);
            rest = &rest[start..];

            match values.iter().find(|(key, _)| rest.starts_with(key)) {
                Some((key, value)) => {
                    result.push_str(value);
                    rest = &rest[key.len()..];
                }
                None => {
                    result.push('{');
                    rest = &rest[1..];
                }
            }
        }

        result.push_str(rest);
        result
    }

    fn split(name: &str) -> (&str, Option<&str>) {
        let path = Path::new(name);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
        let ext = path.extension().and_then(|e| e.to_str());

        (stem, ext)
    }
}

impl Default for TemplateNameTransformation {
    fn default() -> Self {
        Self {
            template: "duplicate_{name}".to_owned(),
        }
    }
}

impl NameTransformation for TemplateNameTransformation {
    fn transform(&self, name: &str, num: u32) -> String {
        let (stem, ext) = Self::split(name);
        let number = num.to_string();

        // у файла без расширения не оставляем точку от ".{ext}"
        let template = match ext {
            Some(_) => self.template.clone(),
            None => self.template.replace(".{ext}", ""),
        };

        let result = Self::render(
            &template,
            &[
                ("{name}", name),
                ("{stem}", stem),
                ("{ext}", ext.unwrap_or("")),
                ("{num}", &number),
            ],
        );

        if self.template.contains("{num}") || num < 2 {
            return result;
        }

        // без {num} повторные попытки всё равно должны давать новые имена
        if let Some(ext) = ext {
            if let Some(head) = result.strip_suffix(&format!(".{ext}")) {
                return format!("{head}_{num}.{ext}");
            }
        }

        format!("{result}_{num}")
    }
}
