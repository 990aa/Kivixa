//! Calculus operations: differentiation, integration, equation solving

use crate::basic::preprocess_expression;
use fasteval::{Compiler, Evaler, Slab};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Result of calculus operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculusResult {
    pub success: bool,
    pub value: f64,
    pub symbolic: Option<String>,
    pub error: Option<String>,
}

impl CalculusResult {
    pub fn value(val: f64) -> Self {
        Self {
            success: true,
            value: val,
            symbolic: None,
            error: None,
        }
    }

    pub fn symbolic(expr: &str) -> Self {
        Self {
            success: true,
            value: f64::NAN,
            symbolic: Some(expr.to_string()),
            error: None,
        }
    }

    pub fn with_both(val: f64, expr: &str) -> Self {
        Self {
            success: true,
            value: val,
            symbolic: Some(expr.to_string()),
            error: None,
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            success: false,
            value: f64::NAN,
            symbolic: None,
            error: Some(msg.to_string()),
        }
    }
}

/// Result of evaluating a gradient in the requested variable order.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradientResult {
    pub success: bool,
    pub values: Vec<f64>,
    pub error: Option<String>,
}

impl GradientResult {
    fn values(values: Vec<f64>) -> Self {
        Self {
            success: true,
            values,
            error: None,
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            success: false,
            values: vec![],
            error: Some(msg.to_string()),
        }
    }
}

/// Result of computing a Taylor series with finite, usable coefficients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaylorSeriesResult {
    pub success: bool,
    pub coefficients: Vec<f64>,
    pub error: Option<String>,
}

impl TaylorSeriesResult {
    fn coefficients(coefficients: Vec<f64>) -> Self {
        Self {
            success: true,
            coefficients,
            error: None,
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            success: false,
            coefficients: vec![],
            error: Some(msg.to_string()),
        }
    }
}

/// Result of equation solving
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolveResult {
    pub success: bool,
    pub roots: Vec<f64>,
    pub iterations: usize,
    pub error: Option<String>,
}

impl SolveResult {
    pub fn roots(roots: Vec<f64>, iters: usize) -> Self {
        Self {
            success: true,
            roots,
            iterations: iters,
            error: None,
        }
    }

    pub fn error(msg: &str) -> Self {
        Self {
            success: false,
            roots: vec![],
            iterations: 0,
            error: Some(msg.to_string()),
        }
    }
}

/// Evaluate expression with given variable value
fn eval_at(expr: &str, var: &str, val: f64) -> Result<f64, String> {
    let parser = fasteval::Parser::new();
    let mut slab = Slab::new();

    let compiled = parser
        .parse(&preprocess_expression(expr), &mut slab.ps)
        .map_err(|e| format!("Parse error: {:?}", e))?
        .from(&slab.ps)
        .compile(&slab.ps, &mut slab.cs);

    let mut map = BTreeMap::new();
    map.insert(var.to_string(), val);

    compiled
        .eval(&slab, &mut map)
        .map_err(|e| format!("Eval error: {:?}", e))
}

/// Numerical differentiation using central difference
pub fn differentiate(
    expression: &str,
    variable: &str,
    at_value: f64,
    order: u32,
) -> CalculusResult {
    if !at_value.is_finite() || order > 12 {
        return CalculusResult::error(
            "Point must be finite and derivative order must be at most 12",
        );
    }

    if order == 0 {
        match eval_at(expression, variable, at_value) {
            Ok(val) => return CalculusResult::value(val),
            Err(e) => return CalculusResult::error(&e),
        }
    }

    let h = 1e-6;

    if order == 1 {
        // First derivative: (f(x+h) - f(x-h)) / (2h)
        let f_plus = match eval_at(expression, variable, at_value + h) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let f_minus = match eval_at(expression, variable, at_value - h) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let derivative = (f_plus - f_minus) / (2.0 * h);
        CalculusResult::value(derivative)
    } else if order == 2 {
        // Second derivative: (f(x+h) - 2f(x) + f(x-h)) / h²
        let f_plus = match eval_at(expression, variable, at_value + h) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let f_center = match eval_at(expression, variable, at_value) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let f_minus = match eval_at(expression, variable, at_value - h) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let derivative = (f_plus - 2.0 * f_center + f_minus) / (h * h);
        CalculusResult::value(derivative)
    } else {
        // Higher order derivatives using recursive finite differences
        let h_adj = h.powf(1.0 / order as f64);

        fn finite_diff(expr: &str, var: &str, x: f64, h: f64, n: u32) -> Result<f64, String> {
            if n == 0 {
                return eval_at(expr, var, x);
            }
            let d1 = finite_diff(expr, var, x + h / 2.0, h, n - 1)?;
            let d2 = finite_diff(expr, var, x - h / 2.0, h, n - 1)?;
            Ok((d1 - d2) / h)
        }

        match finite_diff(expression, variable, at_value, h_adj, order) {
            Ok(val) => CalculusResult::value(val),
            Err(e) => CalculusResult::error(&e),
        }
    }
}

/// Numerical integration using composite Simpson's 1/3 rule.
pub fn integrate(
    expression: &str,
    variable: &str,
    lower_bound: f64,
    upper_bound: f64,
    num_intervals: u32,
) -> CalculusResult {
    if !lower_bound.is_finite() || !upper_bound.is_finite() {
        return CalculusResult::error("Integration bounds must be finite");
    }
    if lower_bound == upper_bound {
        return CalculusResult::value(0.0);
    }

    if num_intervals > 1_000_000 {
        return CalculusResult::error("Too many integration intervals (max 1000000)");
    }
    let (lower_bound, upper_bound, sign) = if lower_bound < upper_bound {
        (lower_bound, upper_bound, 1.0)
    } else {
        (upper_bound, lower_bound, -1.0)
    };

    let n = if num_intervals < 2 {
        100
    } else {
        num_intervals
    };
    let n = if n % 2 == 1 { n + 1 } else { n }; // Must be even for Simpson's

    let h = (upper_bound - lower_bound) / n as f64;
    let mut sum = 0.0;

    // Simpson's 1/3 rule
    for i in 0..=n {
        let x = lower_bound + i as f64 * h;
        let y = match eval_at(expression, variable, x) {
            Ok(v) if v.is_finite() => v,
            Ok(_) => return CalculusResult::error("Integrand returned a non-finite value"),
            Err(e) => return CalculusResult::error(&e),
        };

        let coeff = if i == 0 || i == n {
            1.0
        } else if i % 2 == 1 {
            4.0
        } else {
            2.0
        };

        sum += coeff * y;
    }

    let result = sign * (h / 3.0) * sum;
    CalculusResult::value(result)
}

/// Solve equation f(x) = 0 using Newton-Raphson method
pub fn solve_equation(
    expression: &str,
    variable: &str,
    initial_guess: f64,
    tolerance: f64,
    max_iterations: u32,
) -> SolveResult {
    if !initial_guess.is_finite() || !tolerance.is_finite() {
        return SolveResult::error("Initial guess and tolerance must be finite");
    }
    let tol = if tolerance <= 0.0 { 1e-10 } else { tolerance };
    let max_iter = if max_iterations == 0 {
        100
    } else {
        max_iterations
    };
    let h = 1e-8;

    let mut x = initial_guess;

    for i in 0..max_iter {
        let iterations = i + 1;

        let fx = match eval_at(expression, variable, x) {
            Ok(v) if v.is_finite() => v,
            Ok(_) => return SolveResult::error("Function returned a non-finite value"),
            Err(e) => return SolveResult::error(&e),
        };

        if fx.abs() < tol {
            return SolveResult::roots(vec![x], iterations as usize);
        }

        // Numerical derivative
        let fx_plus = match eval_at(expression, variable, x + h) {
            Ok(v) => v,
            Err(e) => return SolveResult::error(&e),
        };
        let fx_minus = match eval_at(expression, variable, x - h) {
            Ok(v) => v,
            Err(e) => return SolveResult::error(&e),
        };
        let fpx = (fx_plus - fx_minus) / (2.0 * h);

        if !fpx.is_finite() || fpx.abs() < 1e-15 {
            return SolveResult::error("Derivative near zero, cannot continue");
        }

        let x_new = x - fx / fpx;
        if !x_new.is_finite() {
            return SolveResult::error("Newton iteration produced a non-finite value");
        }

        if (x_new - x).abs() < tol {
            return SolveResult::roots(vec![x_new], iterations as usize);
        }

        x = x_new;
    }

    SolveResult::error(&format!(
        "Did not converge within {} iterations. Last value: {}",
        max_iter, x
    ))
}

/// Find multiple roots using bisection across an interval
pub fn find_roots_in_interval(
    expression: &str,
    variable: &str,
    start: f64,
    end: f64,
    num_samples: u32,
) -> SolveResult {
    if !start.is_finite() || !end.is_finite() || start >= end {
        return SolveResult::error("Root-search bounds must be finite and start before end");
    }
    if num_samples > 1_000_000 {
        return SolveResult::error("Too many root-search samples (max 1000000)");
    }
    let samples = if num_samples < 10 { 100 } else { num_samples };
    let step = (end - start) / samples as f64;
    let x_values: Vec<f64> = (0..=samples)
        .map(|index| start + index as f64 * step)
        .collect();
    let y_values: Vec<Option<f64>> = x_values
        .iter()
        .map(|&x| {
            eval_at(expression, variable, x)
                .ok()
                .filter(|value| value.is_finite())
        })
        .collect();
    let mut roots = Vec::new();
    let mut iterations = 0;

    for (index, (&x, y)) in x_values.iter().zip(&y_values).enumerate() {
        if y.is_some_and(|value| value.abs() <= 1e-10) {
            add_unique_root(&mut roots, x);
        }

        if index > 0 && index + 1 < x_values.len() {
            if let (Some(previous), Some(current), Some(next)) = (
                y_values[index - 1].map(f64::abs),
                y.map(f64::abs),
                y_values[index + 1].map(f64::abs),
            ) {
                if current <= previous && current <= next && current > 1e-10 {
                    if let Some(candidate) = minimize_absolute_value(
                        expression,
                        variable,
                        x_values[index - 1],
                        x_values[index + 1],
                    ) {
                        if eval_at(expression, variable, candidate)
                            .is_ok_and(|value| value.is_finite() && value.abs() <= 1e-8)
                        {
                            add_unique_root(&mut roots, candidate);
                        }
                    }
                }
            }
        }

        if index == 0 {
            continue;
        }
        let (Some(mut fa), Some(fb)) = (y_values[index - 1], *y) else {
            continue;
        };
        if fa.is_sign_negative() == fb.is_sign_negative() || fa.abs() <= 1e-10 || fb.abs() <= 1e-10
        {
            continue;
        }

        let (mut a, mut b) = (x_values[index - 1], x);
        for _ in 0..50 {
            iterations += 1;
            let mid = (a + b) / 2.0;
            let Ok(fm) = eval_at(expression, variable, mid) else {
                break;
            };
            if !fm.is_finite() {
                break;
            }
            if fm.abs() <= 1e-10 || (b - a).abs() / 2.0 <= 1e-10 {
                add_unique_root(&mut roots, mid);
                break;
            }
            if fa.is_sign_negative() != fm.is_sign_negative() {
                b = mid;
            } else {
                a = mid;
                fa = fm;
            }
        }
    }

    roots.sort_by(f64::total_cmp);
    SolveResult::roots(roots, iterations)
}

fn add_unique_root(roots: &mut Vec<f64>, candidate: f64) {
    if candidate.is_finite()
        && roots
            .iter()
            .all(|root| (root - candidate).abs() > 1e-8 * root.abs().max(candidate.abs()).max(1.0))
    {
        roots.push(candidate);
    }
}

fn minimize_absolute_value(
    expression: &str,
    variable: &str,
    mut left: f64,
    mut right: f64,
) -> Option<f64> {
    let ratio = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut x1 = right - ratio * (right - left);
    let mut x2 = left + ratio * (right - left);
    let abs_value = |x| {
        eval_at(expression, variable, x)
            .ok()
            .filter(|value| value.is_finite())
            .map_or(f64::INFINITY, f64::abs)
    };
    let mut y1 = abs_value(x1);
    let mut y2 = abs_value(x2);
    for _ in 0..64 {
        if y1 <= y2 {
            right = x2;
            x2 = x1;
            y2 = y1;
            x1 = right - ratio * (right - left);
            y1 = abs_value(x1);
        } else {
            left = x1;
            x1 = x2;
            y1 = y2;
            x2 = left + ratio * (right - left);
            y2 = abs_value(x2);
        }
    }
    let candidate = (left + right) / 2.0;
    abs_value(candidate).is_finite().then_some(candidate)
}

/// Compute limit numerically
pub fn compute_limit(
    expression: &str,
    variable: &str,
    approach_value: f64,
    from_left: bool,
    from_right: bool,
) -> CalculusResult {
    if !approach_value.is_finite() || (!from_left && !from_right) {
        return CalculusResult::error(
            "Limit point must be finite and at least one direction is required",
        );
    }

    let hs = [1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8];
    let mut values = Vec::new();

    for &h in &hs {
        if from_left && from_right {
            // Two-sided limit
            let left = eval_at(expression, variable, approach_value - h).ok();
            let right = eval_at(expression, variable, approach_value + h).ok();

            match (left, right) {
                (Some(l), Some(r)) if l.is_finite() && r.is_finite() => {
                    if (l - r).abs() <= 1e-6 * l.abs().max(r.abs()).max(1.0) {
                        values.push((l + r) / 2.0);
                    }
                }
                _ => continue,
            }
        } else if from_left {
            match eval_at(expression, variable, approach_value - h) {
                Ok(value) if value.is_finite() => values.push(value),
                _ => {}
            }
        } else if from_right {
            match eval_at(expression, variable, approach_value + h) {
                Ok(value) if value.is_finite() => values.push(value),
                _ => {}
            }
        }
    }

    if values.is_empty() {
        return CalculusResult::error("Could not compute limit");
    }

    // Check convergence
    let Some(&last) = values.last() else {
        return CalculusResult::error("Could not compute a finite limit");
    };
    let second_last = values
        .get(values.len().saturating_sub(2))
        .copied()
        .unwrap_or(last);

    let tolerance = 1e-6 * last.abs().max(second_last.abs()).max(1.0);
    if last.is_finite() && second_last.is_finite() && (last - second_last).abs() <= tolerance {
        CalculusResult::value(last)
    } else if last.is_infinite() {
        CalculusResult::with_both(last, if last > 0.0 { "+∞" } else { "-∞" })
    } else {
        CalculusResult::error("Limit may not exist or did not converge")
    }
}

/// Taylor series expansion coefficients
pub fn taylor_coefficients(
    expression: &str,
    variable: &str,
    around: f64,
    num_terms: u32,
) -> TaylorSeriesResult {
    if !around.is_finite() {
        return TaylorSeriesResult::error("Taylor expansion point must be finite");
    }
    if !(1..=13).contains(&num_terms) {
        return TaylorSeriesResult::error("Taylor series must request between 1 and 13 terms");
    }

    let mut coeffs = Vec::new();
    let mut factorial = 1.0_f64;

    for n in 0..num_terms {
        if n > 0 {
            factorial *= n as f64;
        }

        let deriv = differentiate(expression, variable, around, n);
        if !deriv.success || !deriv.value.is_finite() {
            return TaylorSeriesResult::error(
                &deriv
                    .error
                    .unwrap_or_else(|| format!("Derivative of order {n} is not finite")),
            );
        }
        let coefficient = deriv.value / factorial;
        if !coefficient.is_finite() {
            return TaylorSeriesResult::error(
                format!("Taylor coefficient {n} is not finite").as_str(),
            );
        }
        coeffs.push(coefficient);
    }

    TaylorSeriesResult::coefficients(coeffs)
}

// Partial Differentiation

/// Evaluate expression with multiple variables
fn eval_with_vars(expr: &str, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    let parser = fasteval::Parser::new();
    let mut slab = Slab::new();

    let compiled = parser
        .parse(&preprocess_expression(expr), &mut slab.ps)
        .map_err(|e| format!("Parse error: {:?}", e))?
        .from(&slab.ps)
        .compile(&slab.ps, &mut slab.cs);

    compiled
        .eval(&slab, &mut vars.clone())
        .map_err(|e| format!("Eval error: {:?}", e))
}

/// Partial derivative with respect to one variable
/// Uses central difference: ∂f/∂x ≈ (f(x+h) - f(x-h)) / (2h)
pub fn partial_derivative(
    expression: &str,
    variable: &str,
    point: Vec<(&str, f64)>,
    order: u32,
) -> CalculusResult {
    if order > 12 {
        return CalculusResult::error("Derivative order must be at most 12");
    }
    if point.iter().any(|(_, value)| !value.is_finite()) {
        return CalculusResult::error("Evaluation point values must be finite");
    }
    if order == 0 {
        let vars: BTreeMap<String, f64> = point.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        match eval_with_vars(expression, &vars) {
            Ok(val) => return CalculusResult::value(val),
            Err(e) => return CalculusResult::error(&e),
        }
    }

    let h = 1e-6;
    let mut vars: BTreeMap<String, f64> = point.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let Some(&original) = vars.get(variable) else {
        return CalculusResult::error(&format!("Variable '{variable}' is missing from the point"));
    };

    if order == 1 {
        // f(x+h)
        vars.insert(variable.to_string(), original + h);
        let f_plus = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        // f(x-h)
        vars.insert(variable.to_string(), original - h);
        let f_minus = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        let derivative = (f_plus - f_minus) / (2.0 * h);
        CalculusResult::value(derivative)
    } else if order == 2 {
        // f(x+h)
        vars.insert(variable.to_string(), original + h);
        let f_plus = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        // f(x)
        vars.insert(variable.to_string(), original);
        let f_center = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        // f(x-h)
        vars.insert(variable.to_string(), original - h);
        let f_minus = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        let derivative = (f_plus - 2.0 * f_center + f_minus) / (h * h);
        CalculusResult::value(derivative)
    } else {
        // Higher order using recursive approach
        let h_adj = h.powf(1.0 / order as f64);

        fn partial_finite_diff(
            expr: &str,
            var: &str,
            vars: &BTreeMap<String, f64>,
            h: f64,
            n: u32,
        ) -> Result<f64, String> {
            if n == 0 {
                return eval_with_vars(expr, vars);
            }
            let original = *vars.get(var).ok_or("Variable not found")?;

            let mut vars_plus = vars.clone();
            vars_plus.insert(var.to_string(), original + h / 2.0);
            let d1 = partial_finite_diff(expr, var, &vars_plus, h, n - 1)?;

            let mut vars_minus = vars.clone();
            vars_minus.insert(var.to_string(), original - h / 2.0);
            let d2 = partial_finite_diff(expr, var, &vars_minus, h, n - 1)?;

            Ok((d1 - d2) / h)
        }

        match partial_finite_diff(expression, variable, &vars, h_adj, order) {
            Ok(val) => CalculusResult::value(val),
            Err(e) => CalculusResult::error(&e),
        }
    }
}

/// Mixed partial derivative ∂²f/∂x∂y
/// Uses central differences for both variables
pub fn mixed_partial_derivative(
    expression: &str,
    var1: &str,
    var2: &str,
    point: Vec<(&str, f64)>,
) -> CalculusResult {
    if var1 == var2 {
        return CalculusResult::error("Mixed partial variables must be distinct");
    }
    if point.iter().any(|(_, value)| !value.is_finite()) {
        return CalculusResult::error("Evaluation point values must be finite");
    }
    let h = 1e-5;
    let vars: BTreeMap<String, f64> = point.iter().map(|(k, v)| (k.to_string(), *v)).collect();

    let Some(&x0) = vars.get(var1) else {
        return CalculusResult::error(&format!("Variable '{var1}' is missing from the point"));
    };
    let Some(&y0) = vars.get(var2) else {
        return CalculusResult::error(&format!("Variable '{var2}' is missing from the point"));
    };

    // ∂²f/∂x∂y ≈ [f(x+h,y+h) - f(x+h,y-h) - f(x-h,y+h) + f(x-h,y-h)] / (4h²)
    let mut v_pp = vars.clone();
    v_pp.insert(var1.to_string(), x0 + h);
    v_pp.insert(var2.to_string(), y0 + h);

    let mut v_pm = vars.clone();
    v_pm.insert(var1.to_string(), x0 + h);
    v_pm.insert(var2.to_string(), y0 - h);

    let mut v_mp = vars.clone();
    v_mp.insert(var1.to_string(), x0 - h);
    v_mp.insert(var2.to_string(), y0 + h);

    let mut v_mm = vars.clone();
    v_mm.insert(var1.to_string(), x0 - h);
    v_mm.insert(var2.to_string(), y0 - h);

    let f_pp = match eval_with_vars(expression, &v_pp) {
        Ok(v) => v,
        Err(e) => return CalculusResult::error(&e),
    };
    let f_pm = match eval_with_vars(expression, &v_pm) {
        Ok(v) => v,
        Err(e) => return CalculusResult::error(&e),
    };
    let f_mp = match eval_with_vars(expression, &v_mp) {
        Ok(v) => v,
        Err(e) => return CalculusResult::error(&e),
    };
    let f_mm = match eval_with_vars(expression, &v_mm) {
        Ok(v) => v,
        Err(e) => return CalculusResult::error(&e),
    };

    let mixed = (f_pp - f_pm - f_mp + f_mm) / (4.0 * h * h);
    CalculusResult::value(mixed)
}

/// Gradient vector (all first partial derivatives) in the requested variable order.
pub fn gradient(expression: &str, variables: &[&str], point: Vec<(&str, f64)>) -> GradientResult {
    if variables.is_empty() || variables.iter().any(|variable| variable.is_empty()) {
        return GradientResult::error("At least one non-empty variable is required");
    }
    if point.iter().any(|(_, value)| !value.is_finite()) {
        return GradientResult::error("Evaluation point values must be finite");
    }
    for (index, variable) in variables.iter().enumerate() {
        if variables[..index].contains(variable) {
            return GradientResult::error(&format!("Variable '{variable}' is duplicated"));
        }
    }

    let mut values = Vec::with_capacity(variables.len());
    for &variable in variables {
        let result = partial_derivative(expression, variable, point.clone(), 1);
        if !result.success {
            return GradientResult::error(&result.error.unwrap_or_else(|| {
                format!("Could not compute partial derivative for '{variable}'")
            }));
        }
        if !result.value.is_finite() {
            return GradientResult::error(&format!(
                "Partial derivative for '{variable}' is not finite"
            ));
        }
        values.push(result.value);
    }
    GradientResult::values(values)
}

// Multiple Integration

/// Double integral using iterated Simpson's rule
/// ∫∫ f(x,y) dx dy over [x_min, x_max] × [y_min, y_max]
#[allow(clippy::too_many_arguments)]
pub fn double_integral(
    expression: &str,
    x_var: &str,
    y_var: &str,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    num_intervals: u32,
) -> CalculusResult {
    if x_var == y_var {
        return CalculusResult::error("Integration variables must be distinct");
    }
    if ![x_min, x_max, y_min, y_max]
        .iter()
        .all(|bound| bound.is_finite())
        || x_min >= x_max
        || y_min >= y_max
    {
        return CalculusResult::error("Lower bounds must be less than upper bounds");
    }

    let n = if num_intervals < 4 { 50 } else { num_intervals };
    if n > 500 {
        return CalculusResult::error("Too many double-integration intervals per axis (max 500)");
    }
    let n = if n % 2 == 1 { n + 1 } else { n }; // Must be even for Simpson's

    let hx = (x_max - x_min) / n as f64;
    let hy = (y_max - y_min) / n as f64;

    let mut sum = 0.0;

    for i in 0..=n {
        let x = x_min + i as f64 * hx;
        let wx = if i == 0 || i == n {
            1.0
        } else if i % 2 == 1 {
            4.0
        } else {
            2.0
        };

        for j in 0..=n {
            let y = y_min + j as f64 * hy;
            let wy = if j == 0 || j == n {
                1.0
            } else if j % 2 == 1 {
                4.0
            } else {
                2.0
            };

            let mut vars = BTreeMap::new();
            vars.insert(x_var.to_string(), x);
            vars.insert(y_var.to_string(), y);

            let f_val = match eval_with_vars(expression, &vars) {
                Ok(v) => v,
                Err(e) => return CalculusResult::error(&e),
            };

            sum += wx * wy * f_val;
        }
    }

    let result = (hx / 3.0) * (hy / 3.0) * sum;
    CalculusResult::value(result)
}

/// Triple integral using iterated Simpson's rule
/// ∫∫∫ f(x,y,z) dx dy dz over [x_min, x_max] × [y_min, y_max] × [z_min, z_max]
#[allow(clippy::too_many_arguments)]
pub fn triple_integral(
    expression: &str,
    x_var: &str,
    y_var: &str,
    z_var: &str,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    z_min: f64,
    z_max: f64,
    num_intervals: u32,
) -> CalculusResult {
    if x_var == y_var || x_var == z_var || y_var == z_var {
        return CalculusResult::error("Integration variables must be distinct");
    }
    if ![x_min, x_max, y_min, y_max, z_min, z_max]
        .iter()
        .all(|bound| bound.is_finite())
        || x_min >= x_max
        || y_min >= y_max
        || z_min >= z_max
    {
        return CalculusResult::error("Lower bounds must be less than upper bounds");
    }

    // Use fewer intervals for triple integral due to O(n³) complexity
    let n = if num_intervals < 4 {
        20
    } else {
        num_intervals.min(40)
    };
    let n = if n % 2 == 1 { n + 1 } else { n };

    let hx = (x_max - x_min) / n as f64;
    let hy = (y_max - y_min) / n as f64;
    let hz = (z_max - z_min) / n as f64;

    let mut sum = 0.0;

    for i in 0..=n {
        let x = x_min + i as f64 * hx;
        let wx = if i == 0 || i == n {
            1.0
        } else if i % 2 == 1 {
            4.0
        } else {
            2.0
        };

        for j in 0..=n {
            let y = y_min + j as f64 * hy;
            let wy = if j == 0 || j == n {
                1.0
            } else if j % 2 == 1 {
                4.0
            } else {
                2.0
            };

            for k in 0..=n {
                let z = z_min + k as f64 * hz;
                let wz = if k == 0 || k == n {
                    1.0
                } else if k % 2 == 1 {
                    4.0
                } else {
                    2.0
                };

                let mut vars = BTreeMap::new();
                vars.insert(x_var.to_string(), x);
                vars.insert(y_var.to_string(), y);
                vars.insert(z_var.to_string(), z);

                let f_val = match eval_with_vars(expression, &vars) {
                    Ok(v) => v,
                    Err(e) => return CalculusResult::error(&e),
                };

                sum += wx * wy * wz * f_val;
            }
        }
    }

    let result = (hx / 3.0) * (hy / 3.0) * (hz / 3.0) * sum;
    CalculusResult::value(result)
}

/// Line integral along a parameterized path
/// ∫_C f(x,y) ds where x = x(t), y = y(t) for t in [t_min, t_max]
pub fn line_integral(
    expression: &str,
    x_param: &str, // expression for x(t)
    y_param: &str, // expression for y(t)
    t_var: &str,
    t_min: f64,
    t_max: f64,
    num_intervals: u32,
) -> CalculusResult {
    if !t_min.is_finite() || !t_max.is_finite() || t_min >= t_max {
        return CalculusResult::error("t_min must be less than t_max");
    }

    let n = if num_intervals < 10 {
        100
    } else {
        num_intervals
    };
    if n > 1_000_000 {
        return CalculusResult::error("Too many line-integral intervals (max 1000000)");
    }
    let h = (t_max - t_min) / n as f64;

    let mut sum = 0.0;

    for i in 0..n {
        let t = t_min + i as f64 * h;
        let t_next = t + h;
        let t_mid = t + h / 2.0;

        // Evaluate x(t), y(t) at midpoint
        let x_val = match eval_at(x_param, t_var, t_mid) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };
        let y_val = match eval_at(y_param, t_var, t_mid) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        // Evaluate f at (x(t), y(t))
        let mut vars = BTreeMap::new();
        vars.insert("x".to_string(), x_val);
        vars.insert("y".to_string(), y_val);
        let f_val = match eval_with_vars(expression, &vars) {
            Ok(v) => v,
            Err(e) => return CalculusResult::error(&e),
        };

        // Compute ds = sqrt(dx² + dy²)
        let x1 = match eval_at(x_param, t_var, t) {
            Ok(value) if value.is_finite() => value,
            Ok(_) => return CalculusResult::error("Path returned a non-finite value"),
            Err(error) => return CalculusResult::error(&error),
        };
        let x2 = match eval_at(x_param, t_var, t_next) {
            Ok(value) if value.is_finite() => value,
            Ok(_) => return CalculusResult::error("Path returned a non-finite value"),
            Err(error) => return CalculusResult::error(&error),
        };
        let y1 = match eval_at(y_param, t_var, t) {
            Ok(value) if value.is_finite() => value,
            Ok(_) => return CalculusResult::error("Path returned a non-finite value"),
            Err(error) => return CalculusResult::error(&error),
        };
        let y2 = match eval_at(y_param, t_var, t_next) {
            Ok(value) if value.is_finite() => value,
            Ok(_) => return CalculusResult::error("Path returned a non-finite value"),
            Err(error) => return CalculusResult::error(&error),
        };

        let ds = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        sum += f_val * ds;
    }

    CalculusResult::value(sum)
}
