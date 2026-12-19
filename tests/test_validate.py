import unittest
from pathlib import Path

from scripts.validate import check_qml_delimiters, validate_project


class DelimiterTests(unittest.TestCase):
    def test_valid_qml(self) -> None:
        text = 'PanelWindow { anchors { left: true } Text { text: "}" } }'
        self.assertEqual(check_qml_delimiters(text), [])

    def test_delimiters_in_strings_and_comments_are_ignored(self) -> None:
        text = '// {\nRectangle { color: "#fff" /* } */ }'
        self.assertEqual(check_qml_delimiters(text), [])

    def test_unclosed_delimiter_is_reported(self) -> None:
        errors = check_qml_delimiters("Rectangle {\nText { text: \"Aero\" }")
        self.assertTrue(any("unclosed {" in error for error in errors))

    def test_mismatched_delimiter_is_reported(self) -> None:
        errors = check_qml_delimiters("Rectangle { anchors { left: true ] }")
        self.assertTrue(any("unexpected ]" in error for error in errors))


class ProjectTests(unittest.TestCase):
    def test_project_validation_passes(self) -> None:
        root = Path(__file__).resolve().parent.parent
        self.assertEqual(validate_project(root), [])


if __name__ == "__main__":
    unittest.main()
