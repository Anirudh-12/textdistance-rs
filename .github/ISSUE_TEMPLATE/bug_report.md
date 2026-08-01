---
name: 🐛 Bug Report
about: Report a correctness issue, crash, or unexpected behaviour
title: "bug: <short description>"
labels: ["bug", "needs-triage"]
assignees: []
---

## Summary

A clear, concise description of the bug.

## Reproduction

```python
import textdistance

# Minimal reproduction
result = textdistance.some_algorithm("abc", "xyz")
print(result)  # Expected: X — Got: Y
```

## Expected behaviour

What you expected to happen.

## Actual behaviour

What actually happened. Include the full traceback if applicable.

## Environment

| Field          | Value        |
|----------------|--------------|
| OS             | e.g. Ubuntu 22.04 |
| Python version | e.g. 3.11    |
| Package version | `python -c "import textdistance; print(textdistance.__version__)"` |
| Rust version   | `rustc --version` |

## Additional context

Any other context, screenshots, or related issues.
