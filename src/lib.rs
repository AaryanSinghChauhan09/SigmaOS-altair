#![forbid(unsafe_code)]
//! SigmaOS Altair integration: declarative chart specification management.
use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum AltairError {
    #[error("chart not found: {0}")] ChartNotFound(String),
    #[error("invalid encoding: {0}")] InvalidEncoding(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarkType { Bar, Line, Point, Area, Text, Rect }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AltairEncoding { pub field: String, pub channel: String, pub data_type: String }
impl AltairEncoding {
    pub fn new(field: &str, channel: &str, data_type: &str) -> Result<Self, AltairError> {
        if field.is_empty() { return Err(AltairError::InvalidEncoding("field cannot be empty".into())); }
        Ok(Self { field: field.into(), channel: channel.into(), data_type: data_type.into() })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AltairChart {
    pub id: String, pub title: String, pub mark: MarkType,
    pub encodings: Vec<AltairEncoding>, pub data_url: String,
}
impl AltairChart {
    pub fn new(id: &str, title: &str, mark: MarkType, data_url: &str) -> Self {
        Self { id: id.into(), title: title.into(), mark, encodings: vec![], data_url: data_url.into() }
    }
    pub fn add_encoding(&mut self, e: AltairEncoding) { self.encodings.push(e); }
}

pub struct AltairManager { charts: Vec<AltairChart> }
impl AltairManager {
    pub fn new() -> Self { Self { charts: vec![] } }
    pub fn add_chart(&mut self, c: AltairChart) { self.charts.push(c); }
    pub fn get_chart(&self, id: &str) -> Result<&AltairChart, AltairError> {
        self.charts.iter().find(|c| c.id == id).ok_or_else(|| AltairError::ChartNotFound(id.into()))
    }
    pub fn filter_by_mark(&self, mark: &MarkType) -> Vec<&AltairChart> {
        self.charts.iter().filter(|c| &c.mark == mark).collect()
    }
}
impl Default for AltairManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_chart_with_encoding_aaa() {
        // Arrange
        let mut mgr = AltairManager::new();
        let mut c = AltairChart::new("c1", "Sales Bar", MarkType::Bar, "data/sales.csv");
        c.add_encoding(AltairEncoding::new("month", "x", "ordinal").unwrap());
        c.add_encoding(AltairEncoding::new("revenue", "y", "quantitative").unwrap());
        // Act
        mgr.add_chart(c);
        // Assert
        assert_eq!(mgr.get_chart("c1").unwrap().encodings.len(), 2);
    }
    #[test]
    fn test_filter_by_mark_aaa() {
        // Arrange
        let mut mgr = AltairManager::new();
        mgr.add_chart(AltairChart::new("c2", "Line Chart", MarkType::Line, "data/ts.csv"));
        mgr.add_chart(AltairChart::new("c3", "Bar Chart", MarkType::Bar, "data/cats.csv"));
        // Act
        let lines = mgr.filter_by_mark(&MarkType::Line);
        // Assert
        assert_eq!(lines.len(), 1);
    }
    #[test]
    fn test_chart_not_found_aaa() {
        // Arrange
        let mgr = AltairManager::new();
        // Act / Assert
        assert!(matches!(mgr.get_chart("x"), Err(AltairError::ChartNotFound(_))));
    }
    #[test]
    fn test_invalid_encoding_aaa() {
        // Arrange / Act
        let result = AltairEncoding::new("", "x", "quantitative");
        // Assert
        assert!(matches!(result, Err(AltairError::InvalidEncoding(_))));
    }
}
