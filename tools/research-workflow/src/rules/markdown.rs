use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Table {
    pub line: usize,
    pub header: Vec<String>,
    pub separator: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Debug, Clone)]
pub struct TableRow {
    pub line: usize,
    pub cells: Vec<String>,
}

pub fn tables(text: &str) -> Vec<Table> {
    let mut result = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        if let Some((marker, length)) = fence_marker(line) {
            finish_table(&mut lines, &mut result);
            match fence {
                None => fence = Some((marker, length)),
                Some((current, current_length))
                    if current == marker && length >= current_length =>
                {
                    fence = None;
                }
                _ => {}
            }
            continue;
        }
        if fence.is_none() && is_table_line(line) {
            lines.push((line_number, line));
        } else {
            finish_table(&mut lines, &mut result);
        }
    }
    finish_table(&mut lines, &mut result);
    result
}

fn finish_table(lines: &mut Vec<(usize, &str)>, result: &mut Vec<Table>) {
    if lines.len() >= 2 && is_separator(lines[1].1) {
        let header = split_row(lines[0].1);
        let separator = split_row(lines[1].1);
        let rows = lines[2..]
            .iter()
            .map(|(line, text)| TableRow {
                line: *line,
                cells: split_row(text),
            })
            .collect();
        result.push(Table {
            line: lines[0].0,
            header,
            separator,
            rows,
        });
    }
    lines.clear();
}

fn is_table_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|') && trimmed.ends_with('|')
}

fn is_separator(line: &str) -> bool {
    !split_row(line).is_empty()
        && split_row(line).iter().all(|cell| {
            let trimmed = cell.trim();
            trimmed.len() >= 3
                && trimmed
                    .chars()
                    .all(|character| matches!(character, '-' | ':' | ' '))
                && trimmed.contains('-')
        })
}

pub fn split_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for character in trimmed.chars() {
        if escaped {
            current.push(character);
            escaped = false;
        } else if character == '\\' {
            escaped = true;
            current.push(character);
        } else if character == '|' {
            cells.push(clean_cell(&current));
            current.clear();
        } else {
            current.push(character);
        }
    }
    cells.push(clean_cell(&current));
    cells
}

fn clean_cell(cell: &str) -> String {
    cell.trim().replace("\\|", "|")
}

pub fn source_id(cell: &str) -> String {
    let cell = cell.trim().trim_matches('`');
    if let Some(label) = cell.strip_prefix('[')
        && let Some(end) = label.find("](")
    {
        return label[..end].trim().to_owned();
    }
    cell.to_owned()
}

pub fn identifiers(text: &str) -> Vec<String> {
    let characters = text.chars().collect::<Vec<_>>();
    let mut result = Vec::new();
    let mut index = 0;
    while index + 2 < characters.len() {
        let prefix = characters[index];
        if matches!(prefix, 'P' | 'I' | 'F' | 'N')
            && characters[index + 1].is_ascii_digit()
            && characters[index + 2].is_ascii_digit()
            && (index == 0 || !characters[index - 1].is_alphanumeric())
            && (index + 3 == characters.len() || !characters[index + 3].is_alphanumeric())
        {
            result.push(characters[index..index + 3].iter().collect());
            index += 3;
        } else {
            index += 1;
        }
    }
    result
}

pub fn fence_marker(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let length = trimmed
        .chars()
        .take_while(|character| *character == marker)
        .count();
    (length >= 3).then_some((marker, length))
}

pub fn heading_anchors(text: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut counts = BTreeMap::<String, usize>::new();
    let mut fence = None;
    for line in text.lines() {
        if let Some((marker, length)) = fence_marker(line) {
            match fence {
                None => fence = Some((marker, length)),
                Some((current, current_length))
                    if current == marker && length >= current_length =>
                {
                    fence = None;
                }
                _ => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let trimmed = line.trim_start();
        let level = trimmed
            .chars()
            .take_while(|character| *character == '#')
            .count();
        if level == 0 || level > 6 || !trimmed[level..].starts_with(char::is_whitespace) {
            continue;
        }
        let mut title = trimmed[level..]
            .trim()
            .trim_end_matches('#')
            .trim()
            .to_owned();
        while let Some(start) = title.find("](") {
            let Some(open) = title[..start].rfind('[') else {
                break;
            };
            let Some(end) = title[start + 2..].find(')') else {
                break;
            };
            title.replace_range(start..start + 2 + end + 1, "");
            title.remove(open);
        }
        let title = title
            .replace(['`', '*', '_', '~'], "")
            .trim()
            .to_lowercase();
        let mut slug = String::new();
        for character in title.chars() {
            if character.is_whitespace() {
                slug.push('-');
            } else if character == '-' || character == '_' || character.is_alphanumeric() {
                slug.push(character);
            }
        }
        let count = counts.entry(slug.clone()).or_default();
        anchors.push(if *count == 0 {
            slug
        } else {
            format!("{slug}-{count}")
        });
        *count += 1;
    }
    anchors
}

pub fn is_placeholder(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.is_empty() || trimmed == "…" || trimmed == "..." || trimmed == "待填写"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escaped_pipes_and_identifiers() {
        let table = tables("| 编号 | 内容 |\n| --- | --- |\n| F01 | a \\| b |\n");
        assert_eq!(table[0].rows[0].cells, ["F01", "a | b"]);
        assert_eq!(
            identifiers("P01、I02、F03、N04、XF05、P001"),
            ["P01", "I02", "F03", "N04"]
        );
    }

    #[test]
    fn generates_duplicate_heading_anchors() {
        assert_eq!(
            heading_anchors("# 标题\n## 标题\n## 标题"),
            ["标题", "标题-1", "标题-2"]
        );
    }
}
