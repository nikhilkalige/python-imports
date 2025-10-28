use std::{fmt, fmt::Display, str::FromStr};

/// A node in the Python import timing hierarchy.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportNode {
    pub name: String,
    pub self_time_us: u64,
    pub cumulative_time_us: u64,
    pub children: Vec<ImportNode>,
}

impl Display for ImportNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Name: {}, Time: {} us, Cumulative: {} us",
            self.name, self.self_time_us, self.cumulative_time_us
        )
    }
}

impl ImportNode {
    pub fn new(name: String, self_time_us: u64, cumulative_time_us: u64) -> Self {
        Self {
            name,
            self_time_us,
            cumulative_time_us,
            children: Vec::new(),
        }
    }

    pub fn total_nodes(&self) -> usize {
        1 + self
            .children
            .iter()
            .map(|child| child.total_nodes())
            .sum::<usize>()
    }
}

/// The full tree returned from parsing an import time report.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportTree {
    pub roots: Vec<ImportNode>,
}

impl ImportTree {
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    pub fn total_nodes(&self) -> usize {
        self.roots.iter().map(|node| node.total_nodes()).sum()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub kind: ParseErrorKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseErrorKind {
    MissingPrefix,
    MissingColumns,
    InvalidNumber(&'static str),
    EmptyModuleName,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ParseErrorKind::MissingPrefix => {
                write!(f, "line {}: missing `import time:` prefix", self.line)
            }
            ParseErrorKind::MissingColumns => {
                write!(
                    f,
                    "line {}: expected three columns separated by `|`",
                    self.line
                )
            }
            ParseErrorKind::InvalidNumber(field) => {
                write!(f, "line {}: invalid number in {}", self.line, field)
            }
            ParseErrorKind::EmptyModuleName => {
                write!(f, "line {}: module name is empty", self.line)
            }
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_import_time_report(input: &str) -> Result<ImportTree, ParseError> {
    let mut tree = ImportTree::default();
    let mut stack: Vec<(usize, Vec<usize>)> = Vec::new();

    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim_end();
        if line.is_empty() {
            continue;
        }

        if !line.starts_with("import time:") {
            continue;
        }

        let fields = line["import time:".len()..].split('|').collect::<Vec<_>>();
        if fields.len() != 3 {
            return Err(ParseError {
                line: line_no,
                kind: ParseErrorKind::MissingColumns,
            });
        }

        let lhs = fields[0].trim();
        // Skip the header row that contains the column labels.
        if lhs.contains("self") {
            continue;
        }

        let rhs = fields[1].trim();
        let module_segment = fields[2];

        let self_time = lhs.parse::<u64>().map_err(|_| ParseError {
            line: line_no,
            kind: ParseErrorKind::InvalidNumber("self column"),
        })?;

        let cumulative_time = rhs.parse::<u64>().map_err(|_| ParseError {
            line: line_no,
            kind: ParseErrorKind::InvalidNumber("cumulative column"),
        })?;

        let indent = module_segment
            .chars()
            .take_while(|c| c.is_whitespace())
            .count();

        let module_name = module_segment.trim();
        if module_name.is_empty() {
            return Err(ParseError {
                line: line_no,
                kind: ParseErrorKind::EmptyModuleName,
            });
        }

        let node = ImportNode::new(module_name.to_owned(), self_time, cumulative_time);

        while let Some((prev_indent, _)) = stack.last() {
            if indent <= *prev_indent {
                stack.pop();
            } else {
                break;
            }
        }

        let path = if let Some((_, parent_path)) = stack.last() {
            let mut current_path = parent_path.clone();
            let idx = append_node(&mut tree.roots, &current_path, node);
            current_path.push(idx);
            current_path
        } else {
            let idx = append_node(&mut tree.roots, &[], node);
            vec![idx]
        };

        stack.push((indent, path));
    }

    Ok(tree)
}

fn append_node(roots: &mut Vec<ImportNode>, parent_path: &[usize], node: ImportNode) -> usize {
    if parent_path.is_empty() {
        roots.push(node);
        roots.len() - 1
    } else {
        let mut current = &mut roots[parent_path[0]];
        for &idx in &parent_path[1..] {
            current = &mut current.children[idx];
        }
        current.children.push(node);
        current.children.len() - 1
    }
}

/// Parse the output from `python -X importtime` (or `PYTHONPROFILEIMPORTTIME=1`) into a tree.
impl FromStr for ImportTree {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_import_time_report(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"import time: self [us] | cumulative | imported package
import time:       379 |        379 |   _io
import time:        20 |         20 |   marshal
import time:       436 |       1030 | _frozen_importlib_external
import time:       992 |        992 |   time
import time:       208 |       1200 | zipimport
import time:        95 |         95 |     _codecs
import time:       341 |        436 |   codecs
import time:       906 |        906 |   encodings.aliases
import time:      2866 |       4207 | encodings
import time:       508 |        508 | encodings.utf_8
import time:       612 |        612 |       copyreg
import time:       871 |       5029 |     re
import time:       954 |        954 |       _json
import time:       505 |       1459 |     json.scanner
import time:       540 |       7026 |   json.decoder
import time:       702 |        702 |   json.encoder
import time:       634 |       8361 | json
"#;

    #[test]
    fn parses_tree_structure() {
        let tree = parse_import_time_report(SAMPLE).unwrap();
        assert_eq!(tree.roots.len(), 7);

        let zipimport = find_node(&tree.roots, "zipimport").expect("zipimport node missing");
        assert_eq!(zipimport.children.len(), 3);

        let re_node = find_node(&tree.roots, "re").expect("re node missing");
        assert_eq!(re_node.cumulative_time_us, 5029);

        let json = find_node(&tree.roots, "json").expect("json node missing");
        assert!(json.children.is_empty());
    }

    #[test]
    fn errors_on_bad_numbers() {
        let input = "import time: foo | 10 | module";
        let err = parse_import_time_report(input).unwrap_err();
        assert!(matches!(
            err,
            ParseError {
                kind: ParseErrorKind::InvalidNumber("self column"),
                ..
            }
        ));
    }

    #[test]
    fn parses_via_from_str_trait() {
        let tree: ImportTree = SAMPLE.parse().unwrap();
        assert!(!tree.is_empty());
    }

    fn find_node<'a>(nodes: &'a [ImportNode], name: &str) -> Option<&'a ImportNode> {
        for node in nodes {
            if node.name == name {
                return Some(node);
            }
            if let Some(found) = find_node(&node.children, name) {
                return Some(found);
            }
        }
        None
    }
}
