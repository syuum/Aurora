/// LaTeX formula support for TUI rendering
/// 
/// This module provides simple Unicode approximations of LaTeX formulas.
/// For complex formulas, consider rendering to images server-side.

pub fn render_formula(latex_code: &str) -> String {
    let mut output = String::new();
    
    // Simple replacements for common LaTeX patterns
    let replacements = vec![
        ("\\frac{a}{b}", "a/b"),
        ("\\sqrt{x}", "√x"),
        ("\\alpha", "α"),
        ("\\beta", "β"),
        ("\\gamma", "γ"),
        ("\\Delta", "Δ"),
        ("\\pi", "π"),
        ("\\sum", "Σ"),
        ("\\int", "∫"),
        ("\\infty", "∞"),
        ("\\rightarrow", "→"),
        ("\\leftarrow", "←"),
        ("\\Rightarrow", "⇒"),
        ("\\leq", "≤"),
        ("\\geq", "≥"),
        ("\\neq", "≠"),
        ("\\approx", "≈"),
    ];
    
    output = latex_code.to_string();
    for (latex, unicode) in replacements {
        output = output.replace(latex, unicode);
    }
    
    output
}

pub fn is_complex_formula(latex_code: &str) -> bool {
    // Detect complex formulas that need external rendering
    latex_code.contains("\\begin")
        || latex_code.contains("\\matrix")
        || latex_code.contains("\\frac{")
        || latex_code.contains("\\sqrt{")
}
