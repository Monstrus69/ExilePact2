/**
 * The label page's zoom inside the app. A page's pixel is `ratio` physical
 * ones, which in WebView2 is the display's scale times Windows' text size
 * setting (Microsoft's reference, `ICoreWebView2Controller3::RasterizationScale`).
 * Rust sized the boxes by the display's scale alone, so the page is drawn
 * smaller by the rest and its labels stay on Rust's boxes.
 */
export function pageZoom(scalePercent: number, ratio: number): number {
  return ratio > 0 ? scalePercent / 100 / ratio : 1;
}
