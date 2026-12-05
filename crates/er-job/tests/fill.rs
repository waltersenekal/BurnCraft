//! Fill needs closed outlines: what a Fill layer makes of closed, open and holed shapes, and what
//! it says about the shapes it can't fill.

use er_doc::{Document, LayerMode, ShapeKind};
use er_geom::{Affine, BezPath, Point, polyline_path};

fn ring(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    polyline_path(&[Point::new(x0, y0), Point::new(x1, y0), Point::new(x1, y1), Point::new(x0, y1)], true)
}

fn lines(doc: &mut Document, corners: &[(f64, f64)]) {
    for w in corners.windows(2) {
        let pts = [Point::new(w[0].0, w[0].1), Point::new(w[1].0, w[1].1)];
        doc.add_shape(ShapeKind::Path(polyline_path(&pts, false)), Affine::IDENTITY, 0);
    }
}

fn paths(doc: &Document) -> usize {
    er_job::build(doc, None, er_job::BuildOptions::default()).layers.iter().map(|l| l.paths.len()).sum()
}

/// The burned spans of the scanline nearest `y`, left to right.
fn spans_at(job: &er_job::Job, y: f64) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = job.layers[0]
        .paths
        .iter()
        .filter(|p| (p.points[0].y - y).abs() < 0.05)
        .map(|p| {
            let (a, b) = (p.points[0].x, p.points.last().expect("paths have points").x);
            (a.min(b), a.max(b))
        })
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
}

fn fill(doc: &Document) -> er_job::Job {
    er_job::build(doc, None, er_job::BuildOptions::default())
}

#[test]
fn a_closed_shape_on_a_fill_layer_is_scanned() {
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 110.0, 60.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    // 100 × 50 mm at a 0.1 mm interval: a scanline every 0.1 mm.
    assert_eq!(paths(&doc), 500);
}

#[test]
fn a_hole_in_a_closed_shape_stays_empty() {
    let mut path = ring(10.0, 10.0, 110.0, 60.0);
    path.extend(ring(40.0, 25.0, 80.0, 45.0).elements().iter().copied());
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(path), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    let job = er_job::build(&doc, None, er_job::BuildOptions::default());
    // Group the scanlines by row (0.1 mm), left to right whatever way each runs.
    let mut rows: std::collections::BTreeMap<i64, Vec<(f64, f64)>> = std::collections::BTreeMap::new();
    for p in &job.layers[0].paths {
        let y = (p.points[0].y * 10.0).round() as i64;
        rows.entry(y).or_default().push((p.points[0].x.min(p.points[1].x), p.points[0].x.max(p.points[1].x)));
    }
    let mut through = rows.iter().find(|(y, _)| (**y as f64 / 10.0 - 35.0).abs() < 0.05).map(|(_, spans)| spans.clone()).expect("a row through the hole");
    through.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(through.len(), 2, "a row across the hole has one span each side: {through:?}");
    assert!((through[0].0 - 10.0).abs() < 1e-6 && (through[0].1 - 40.0).abs() < 1e-6, "left of the hole: {through:?}");
    assert!((through[1].0 - 80.0).abs() < 1e-6 && (through[1].1 - 110.0).abs() < 1e-6, "right of the hole: {through:?}");
}

#[test]
fn an_outline_inside_an_outline_is_a_hole() {
    // How a DXF ring arrives: an outer outline and an inner one as two separate closed shapes.
    // The fill should stop at the next line, so a row across the middle is two spans, not one.
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 110.0, 60.0)), Affine::IDENTITY, 0);
    doc.add_shape(ShapeKind::Path(ring(40.0, 25.0, 80.0, 45.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    assert_eq!(spans_at(&fill(&doc), 35.05), vec![(10.0, 40.0), (80.0, 110.0)]);
}

#[test]
fn repeated_outlines_dont_cancel_what_is_inside_them() {
    // The same outline twice (importers often repeat one per DXF layer or colour) is still one
    // boundary: the shape inside it stays a hole instead of becoming filled again.
    let mut doc = Document::default();
    for _ in 0..2 {
        doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 110.0, 60.0)), Affine::IDENTITY, 0);
        doc.add_shape(ShapeKind::Path(ring(40.0, 25.0, 80.0, 45.0)), Affine::IDENTITY, 0);
    }
    doc.layers[0].mode = LayerMode::Fill;
    assert_eq!(spans_at(&fill(&doc), 35.05), vec![(10.0, 40.0), (80.0, 110.0)]);
}

#[test]
fn outlines_nested_three_deep_alternate_fill_and_hole() {
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 110.0, 110.0)), Affine::IDENTITY, 0);
    doc.add_shape(ShapeKind::Path(ring(30.0, 30.0, 90.0, 90.0)), Affine::IDENTITY, 0);
    doc.add_shape(ShapeKind::Path(ring(50.0, 50.0, 70.0, 70.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    assert_eq!(spans_at(&fill(&doc), 60.05), vec![(10.0, 30.0), (50.0, 70.0), (90.0, 110.0)]);
}

#[test]
fn overlapping_shapes_merge_instead_of_leaving_a_hole() {
    // Two overlapping rectangles are both outermost: their fill is the union, with no lens-shaped
    // hole where they overlap.
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 60.0, 50.0)), Affine::IDENTITY, 0);
    doc.add_shape(ShapeKind::Path(ring(50.0, 10.0, 100.0, 50.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    assert_eq!(spans_at(&fill(&doc), 30.05), vec![(10.0, 100.0)]);
}

#[test]
fn the_machine_can_set_the_fill_spacing_instead_of_the_layer_interval() {
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 110.0, 60.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    doc.layers[0].interval = 1.0;
    let options = er_job::BuildOptions { fill_interval: Some(0.1), ..er_job::BuildOptions::default() };
    let job = er_job::build(&doc, None, options);
    assert!((job.layers[0].settings.interval - 0.1).abs() < 1e-9);
    assert_eq!(job.layers[0].paths.len(), 500, "100 × 50 mm at 0.1 mm spacing");
}

#[test]
fn edge_contours_go_round_the_outside_before_the_scan_lines() {
    // A 10 mm square, 1 mm interval, two contour rings round the edge; the scan lines fill only
    // the 6 mm square left inside them.
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 20.0, 20.0)), Affine::IDENTITY, 0);
    doc.layers[0].mode = LayerMode::Fill;
    doc.layers[0].interval = 1.0;
    doc.layers[0].edge_contours = 2;
    let job = fill(&doc);
    let contours = job.layers[0].paths.iter().filter(|p| p.points.first() == p.points.last() && p.points.len() > 2).count();
    assert_eq!(contours, 2, "two contour rings first: {:?}", job.layers[0].paths.iter().map(|p| p.points.len()).collect::<Vec<_>>());
    assert!(job.layers[0].paths.len() > contours, "scan lines fill the middle too");
    // The first scan line row is inside the contour rings, not on the square's edge.
    let first_scan = job.layers[0].paths.iter().find(|p| p.points.first() != p.points.last()).expect("a scan line");
    assert!(first_scan.points.iter().all(|p| p.x >= 11.9 && p.x <= 18.1), "inside the contours: {:?}", first_scan.points);
}

#[test]
fn open_lines_on_a_fill_layer_are_reported_not_silently_dropped() {
    // A DXF-style outline of separate lines: there is no inside to fill.
    let mut doc = Document::default();
    lines(&mut doc, &[(20.0, 20.0), (120.0, 20.0), (120.0, 90.0), (20.0, 90.0), (20.0, 20.0)]);
    doc.layers[0].mode = LayerMode::Fill;
    let job = er_job::build(&doc, None, er_job::BuildOptions::default());
    assert!(job.layers.is_empty(), "nothing can be filled");
    let note = job.skipped.iter().find(|(i, _)| *i == 0).map(|(_, w)| w.clone()).expect("the layer says why");
    assert!(note.contains("4 open shape(s)"), "{note}");
    assert!(note.contains("no inside to fill"), "{note}");
    assert!(note.contains("Close Shape"), "it says how to fix it: {note}");
}

#[test]
fn open_lines_on_a_fill_and_line_layer_still_cut_their_outlines() {
    let mut doc = Document::default();
    lines(&mut doc, &[(20.0, 20.0), (120.0, 20.0), (120.0, 90.0), (20.0, 90.0), (20.0, 20.0)]);
    doc.layers[0].mode = LayerMode::FillThenLine;
    let job = er_job::build(&doc, None, er_job::BuildOptions::default());
    assert!(!job.layers.is_empty(), "the lines are still cut");
    let note = job.skipped.iter().find(|(i, _)| *i == 0).map(|(_, w)| w.clone()).expect("the layer says why there is no fill");
    assert!(note.contains("only their outlines are cut"), "{note}");
}

#[test]
fn a_layer_with_nothing_closed_but_a_qr_code_fills_the_code_only() {
    // The mix from a real design: a QR code (closed modules) and an open outline on one layer.
    let mut doc = Document::default();
    doc.add_shape(ShapeKind::Path(ring(10.0, 10.0, 30.0, 30.0)), Affine::IDENTITY, 0);
    lines(&mut doc, &[(50.0, 10.0), (90.0, 10.0), (90.0, 40.0)]);
    doc.layers[0].mode = LayerMode::Fill;
    let job = er_job::build(&doc, None, er_job::BuildOptions::default());
    assert!(!job.layers.is_empty(), "the closed shape still fills");
    assert!(job.skipped.iter().any(|(i, w)| *i == 0 && w.contains("2 open shape(s)")), "{:?}", job.skipped);
}
