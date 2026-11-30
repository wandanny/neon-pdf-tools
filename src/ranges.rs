use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRangeError {
    pub segment: String,
    pub reason: String,
}

impl fmt::Display for PageRangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid range '{}': {}",
            self.segment, self.reason
        )
    }
}

impl std::error::Error for PageRangeError {}

pub fn parse_ranges(expression: &str, page_count: usize) -> Result<Vec<u32>, PageRangeError> {
    if page_count == 0 {
        return Err(PageRangeError {
            segment: expression.to_owned(),
            reason: "document has no pages".to_owned(),
        });
    }

    let mut pages = BTreeSet::new();

    for raw_segment in expression.split(',') {
        let segment = raw_segment.trim();
        if segment.is_empty() {
            return Err(PageRangeError {
                segment: segment.to_owned(),
                reason: "empty segment".to_owned(),
            });
        }

        let parts: Vec<&str> = segment.split('-').collect();
        if parts.len() > 2 {
            return Err(PageRangeError {
                segment: segment.to_owned(),
                reason: "use a page, a-b, a- or -b".to_owned(),
            });
        }

        let start = if parts[0].is_empty() {
            1
        } else {
            parse_page(parts[0], segment, page_count)?
        };
        let end = if parts.len() == 1 {
            start
        } else if parts[1].is_empty() {
            page_count as u32
        } else {
            parse_page(parts[1], segment, page_count)?
        };

        if start > end {
            return Err(PageRangeError {
                segment: segment.to_owned(),
                reason: "start is after end".to_owned(),
            });
        }

        for page in start..=end {
            pages.insert(page);
        }
    }

    if pages.is_empty() {
        return Err(PageRangeError {
            segment: expression.to_owned(),
            reason: "no pages selected".to_owned(),
        });
    }

    Ok(pages.into_iter().collect())
}

fn parse_page(value: &str, segment: &str, page_count: usize) -> Result<u32, PageRangeError> {
    let invalid = || PageRangeError {
        segment: segment.to_owned(),
        reason: format!("'{}' is not a page number", value),
    };
    let page = value.parse::<u32>().map_err(|_| invalid())?;
    if page == 0 || page as usize > page_count {
        return Err(PageRangeError {
            segment: segment.to_owned(),
            reason: format!("page {} is outside 1-{}", page, page_count),
        });
    }
    Ok(page)
}

pub fn compress_label(pages: &[u32]) -> String {
    let mut parts = Vec::new();
    let mut index = 0;
    while index < pages.len() {
        let start = pages[index];
        let mut end = start;
        while index + 1 < pages.len() && pages[index + 1] == end + 1 {
            index += 1;
            end = pages[index];
        }
        parts.push(if start == end {
            start.to_string()
        } else {
            format!("{start}-{end}")
        });
        index += 1;
    }
    parts.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ranges_and_deduplicates() {
        assert_eq!(parse_ranges("1-3,5,7-", 8).unwrap(), vec![1, 2, 3, 5, 7, 8]);
        assert_eq!(parse_ranges("-3, 3", 5).unwrap(), vec![1, 2, 3]);
        assert!(parse_ranges("all", 4)
            .unwrap_err()
            .reason
            .contains("not a page"));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse_ranges("0", 5).is_err());
        assert!(parse_ranges("4-2", 5).is_err());
        assert!(parse_ranges("1-", 0).is_err());
        assert!(parse_ranges("1,,2", 5).is_err());
        assert!(parse_ranges("1-2-3", 5).is_err());
    }

    #[test]
    fn compresses_labels() {
        assert_eq!(compress_label(&[1, 2, 3, 5, 7, 8]), "1-3,5,7-8");
        assert_eq!(compress_label(&[2]), "2");
    }
}
