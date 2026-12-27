use std::fmt::Write as _;
use std::path::Path;

use dangofbt_slimenrf_recording::thermal_dump::{
    self, AxisAnalysis, AxisStatistics, ThermalDump, ThermalDumpError,
};
use serde::Serialize;

use super::write_export;

const BAND_DPS: f64 = 0.01;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalDumpAnalysisSnapshot {
    pub temperature_range_c: Option<[f64; 2]>,
    pub slot_indices: Vec<u16>,
    pub axes: [ThermalAxisSnapshot; 3],
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalAxisSnapshot {
    pub raw: Vec<[f64; 2]>,
    pub linear: Vec<[f64; 2]>,
    pub mls: Vec<[f64; 2]>,
    /// [temperature °C, lower °/s, upper °/s] around the weighted MLS estimate.
    pub mls_band: Vec<[f64; 3]>,
    pub extrapolation_low: Vec<[f64; 2]>,
    pub extrapolation_high: Vec<[f64; 2]>,
    #[serde(with = "Statistics")]
    pub statistics: AxisStatistics,
}

#[derive(Serialize)]
#[serde(remote = "AxisStatistics", rename_all = "camelCase")]
struct Statistics {
    linear_slope: Option<f64>,
    linear_residual_sum_squares: Option<f64>,
    mls_residual_sum_squares: Option<f64>,
    adjacent_slope_range: Option<[f64; 2]>,
    bias_range: f64,
}

impl From<AxisAnalysis> for ThermalAxisSnapshot {
    fn from(axis: AxisAnalysis) -> Self {
        Self {
            raw: axis.raw,
            linear: axis.linear,
            mls_band: axis
                .mls
                .iter()
                .map(|&[t, y]| [t, y - BAND_DPS, y + BAND_DPS])
                .collect(),
            mls: axis.mls,
            extrapolation_low: axis.extrapolation_low,
            extrapolation_high: axis.extrapolation_high,
            statistics: axis.statistics,
        }
    }
}

impl ThermalDumpAnalysisSnapshot {
    pub fn parse_text(text: &str) -> Result<Self, ThermalDumpError> {
        Ok(Self::from_dump(&thermal_dump::parse_text(text)?))
    }

    pub fn from_dump(dump: &ThermalDump) -> Self {
        let analysis = thermal_dump::analyze(dump);
        Self {
            temperature_range_c: analysis.temperature_range_c,
            slot_indices: dump.points.iter().map(|p| p.slot_index).collect(),
            axes: analysis.axes.map(ThermalAxisSnapshot::from),
        }
    }

    pub fn export_svg(&self, path: &Path) -> Result<(), String> {
        let Some([min, max]) = self.temperature_range_c else {
            return Err("No temperature calibration points to export".into());
        };
        let first = &self.axes[0];
        let low = first.extrapolation_low.first().map_or(min, |p| p[0]);
        let high = first.extrapolation_high.last().map_or(max, |p| p[0]);
        let temperatures = plot_range(low, high, 1.0);
        let mut svg = String::from(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="480" viewBox="0 0 1440 480" font-family="sans-serif" font-size="14" fill="#192c40">
<title>Gyroscope bias by temperature</title>
<rect width="1440" height="480" fill="white"/>
<style>.grid{stroke:#d9e0e6}.raw{fill:#192c40;stroke:white}.linear{stroke:#ad490b;stroke-dasharray:8 4}.mls{stroke:#006d75}.band{fill:#b7e5df;stroke:#8dccc5}.extension{stroke:#586782;stroke-dasharray:3 4}polyline{stroke-width:2;fill:none;stroke-linejoin:round;stroke-linecap:round}</style>
<text x="30" y="37" font-size="22" font-weight="bold">Gyroscope bias by temperature</text>
<circle class="raw" cx="516" cy="31" r="4"/><text x="528" y="36">Raw</text>
 "##,
        );
        if !first.mls.is_empty() {
            svg.push_str(r#"
<polyline class="linear" points="610,31 647,31"/><text x="656" y="36">Global linear</text>
<polyline class="mls" points="804,31 841,31"/><text x="850" y="36">Weighted MLS</text>
<rect class="band" x="1008" y="24" width="37" height="14"/><text x="1054" y="36">MLS ±0.01 °/s</text>
 <polyline class="extension" points="1220,31 1257,31"/><text x="1266" y="36">Extrapolation</text>
 "#);
        }
        for ((axis, label), offset) in self.axes.iter().zip(['X', 'Y', 'Z']).zip([0, 480, 960]) {
            let _ = writeln!(
                svg,
                r#"<g transform="translate({offset} 0)"><text x="88" y="88" font-size="18" font-weight="bold">{label} bias (°/s)</text>"#
            );
            axis.draw(&mut svg, temperatures, &self.slot_indices);
            svg.push_str(
                r#"<text x="270" y="452" text-anchor="middle">Temperature (°C)</text></g>"#,
            );
        }
        svg.push_str("</svg>\n");
        write_export(path, svg.as_bytes())
    }
}

fn plot_range(min: f64, max: f64, minimum_span: f64) -> [f64; 2] {
    let middle = min + (max - min) / 2.0;
    let radius = ((max - min).max(minimum_span) * 0.55).max(middle.abs() * 1e-12);
    [middle - radius, middle + radius]
}

impl ThermalAxisSnapshot {
    fn draw(&self, svg: &mut String, [left, right]: [f64; 2], slots: &[u16]) {
        let curves = [
            ("extension", &self.extrapolation_low),
            ("extension", &self.extrapolation_high),
            ("mls", &self.mls),
            ("linear", &self.linear),
        ];
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for &[_, y] in self
            .raw
            .iter()
            .chain(curves.iter().flat_map(|(_, curve)| curve.iter()))
        {
            min = min.min(y);
            max = max.max(y);
        }
        for &[_, lower, upper] in &self.mls_band {
            min = min.min(lower);
            max = max.max(upper);
        }
        let [bottom, top] = plot_range(min, max, 2.0 * BAND_DPS);
        let x = |t: f64| 88.0 + (t - left) / (right - left) * 364.0;
        let y = |bias: f64| 392.0 - (bias - bottom) / (top - bottom) * 280.0;
        for i in 0..=4 {
            let fraction = f64::from(i) / 4.0;
            let t = left + fraction * (right - left);
            let b = bottom + fraction * (top - bottom);
            let (px, py) = (x(t), y(b));
            let _ = writeln!(
                svg,
                r#"<path class="grid" d="M{px:.2} 112v280 M88 {py:.2}h364"/><text x="{px:.2}" y="416" text-anchor="middle">{t:.2}</text><text x="78" y="{py:.2}" dy="5" text-anchor="end">{b:.4}</text>"#
            );
        }
        if !self.mls_band.is_empty() {
            svg.push_str(r#"<polygon class="band" points=""#);
            for &[t, lo, _] in &self.mls_band {
                let _ = write!(svg, "{:.2},{:.2} ", x(t), y(lo));
            }
            for &[t, _, hi] in self.mls_band.iter().rev() {
                let _ = write!(svg, "{:.2},{:.2} ", x(t), y(hi));
            }
            svg.push_str("\"/>\n");
        }
        for (class, curve) in curves {
            if curve.is_empty() {
                continue;
            }
            let _ = write!(svg, r#"<polyline class="{class}" points=""#);
            for &[t, b] in curve {
                let _ = write!(svg, "{:.2},{:.2} ", x(t), y(b));
            }
            svg.push_str("\"/>\n");
        }
        for (&[t, b], slot) in self.raw.iter().zip(slots) {
            let _ = writeln!(
                svg,
                r#"<circle class="raw" cx="{:.2}" cy="{:.2}" r="4"><title>Slot {slot}: {t} °C, {b} °/s</title></circle>"#,
                x(t),
                y(b)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ThermalDumpAnalysisSnapshot, ThermalDumpError};

    const LEGACY: &str = include_str!(
        "../../../dangofbt-slimenrf-recording/src/thermal_dump/fixtures/signed_sparse.txt"
    );

    #[test]
    fn signed_sparse_fits_and_statistics_reach_json() {
        let snapshot = ThermalDumpAnalysisSnapshot::parse_text(LEGACY).unwrap();
        let json = serde_json::to_value(&snapshot).unwrap();
        assert_eq!(json["temperatureRangeC"], serde_json::json!([-12.5, 9.5]));
        assert_eq!(
            json["slotIndices"],
            serde_json::json!([3, 7, 14, 28, 51, 69])
        );
        assert_eq!(json["axes"][2]["raw"][0], serde_json::json!([-12.5, -0.02]));
        for (axis, (slope, intercept)) in json["axes"].as_array().unwrap().iter().zip([
            (0.0025, 0.0),
            (-0.001, 0.0),
            (0.002, 0.005),
        ]) {
            let stats = &axis["statistics"];
            for value in [
                &stats["linearSlope"],
                &stats["adjacentSlopeRange"][0],
                &stats["adjacentSlopeRange"][1],
            ] {
                assert!((value.as_f64().unwrap() - slope).abs() < 1e-12);
            }
            for key in ["linearResidualSumSquares", "mlsResidualSumSquares"] {
                assert!(stats[key].as_f64().unwrap() < 1e-20);
            }
            for key in ["linear", "mls", "extrapolationLow", "extrapolationHigh"] {
                let points = axis[key].as_array().unwrap();
                assert!(!points.is_empty());
                for point in points {
                    let expected = point[0].as_f64().unwrap() * slope + intercept;
                    assert!((point[1].as_f64().unwrap() - expected).abs() < 1e-12);
                }
            }
            let band = &axis["mlsBand"][0];
            let center = -12.5 * slope + intercept;
            assert!((band[1].as_f64().unwrap() - (center - 0.01)).abs() < 1e-12);
            assert!((band[2].as_f64().unwrap() - (center + 0.01)).abs() < 1e-12);
        }
    }

    #[test]
    fn svg_contains_three_plots_with_raw_slot_values_and_fit_envelopes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bias.svg");
        ThermalDumpAnalysisSnapshot::parse_text(LEGACY)
            .unwrap()
            .export_svg(&path)
            .unwrap();
        let svg = std::fs::read_to_string(path).unwrap();
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
        for label in [
            "X bias (°/s)",
            "Y bias (°/s)",
            "Z bias (°/s)",
            "Temperature (°C)",
            "MLS ±0.01 °/s",
            "Slot 69: 9.5 °C, 0.024 °/s",
        ] {
            assert!(svg.contains(label));
        }
        assert_eq!(svg.matches("<polygon class=\"band\"").count(), 3);
        assert_eq!(svg.matches("<title>Slot ").count(), 18);
        assert_eq!(svg.matches("<polyline class=\"linear\"").count(), 4);
        assert_eq!(svg.matches("<polyline class=\"mls\"").count(), 4);
    }

    #[test]
    fn sparse_nonlinear_data_uses_local_fit_for_band() {
        let dump = ThermalDumpAnalysisSnapshot::parse_text(
            "T-Cal dump (3 pts):\n1|-20|3|0|0\n2|0|0|0|0\n3|20|3|0|0\nTotal: 3",
        )
        .unwrap();
        let x = &dump.axes[0];
        assert!((x.linear[0][1] - 2.0).abs() < 1e-12);
        assert!((x.statistics.linear_residual_sum_squares.unwrap() - 6.0).abs() < 1e-12);
        assert_eq!(x.mls[0], [-20.0, 3.0]);
        assert_eq!(x.mls_band[0], [-20.0, 2.99, 3.01]);
        assert_eq!(x.statistics.mls_residual_sum_squares, Some(0.0));
    }

    #[test]
    fn compact_repeated_temperatures_keep_each_slot_and_constant_fit() {
        let dump = ThermalDumpAnalysisSnapshot::parse_text(
            "T-Cal dump (2 pts):\n9|22|1|0|0\n2|22|3|0|0\nTotal: 2",
        )
        .unwrap();
        assert_eq!(dump.slot_indices, [9, 2]);
        let x = &dump.axes[0];
        assert_eq!(x.statistics.adjacent_slope_range, None);
        assert_eq!(x.statistics.linear_residual_sum_squares, Some(2.0));
        assert_eq!(x.statistics.mls_residual_sum_squares, Some(2.0));
        assert_eq!(x.linear[0], [22.0, 2.0]);
        assert_eq!(x.mls[0], [22.0, 2.0]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repeat.svg");
        dump.export_svg(&path).unwrap();
        let svg = std::fs::read_to_string(path).unwrap();
        assert!(!svg.contains("NaN") && !svg.contains("inf"));
    }

    #[test]
    fn one_point_exports_raw_only_and_empty_export_preserves_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("single.svg");
        let single =
            ThermalDumpAnalysisSnapshot::parse_text("T-Cal dump (1 pts):\n7|0|0|0|0\nTotal: 1")
                .unwrap();
        assert!(single.axes[0].mls_band.is_empty());
        single.export_svg(&path).unwrap();
        let empty = ThermalDumpAnalysisSnapshot::parse_text("No T-Cal points").unwrap();
        assert!(empty.export_svg(&path).is_err());
        let svg = std::fs::read_to_string(path).unwrap();
        assert_eq!(svg.matches("Slot 7: 0 °C, 0 °/s").count(), 3);
        assert!(!svg.contains("<polygon") && !svg.contains("NaN"));
        assert!(matches!(
            ThermalDumpAnalysisSnapshot::parse_text("T-Cal dump (1 pts):\n7|0|0|0|0"),
            Err(ThermalDumpError::IncompleteDump)
        ));
    }
}
