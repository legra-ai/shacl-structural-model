"""Dependabot merges must use the dedicated App without release authority."""
from pathlib import Path
import unittest


class DependabotPolicyTests(unittest.TestCase):
    def test_shared_action_updates_are_grouped(self):
        root = Path(__file__).resolve().parents[1]
        config = (root / ".github/dependabot.yml").read_text()
        actions = config.split("package-ecosystem: github-actions", 1)[1]
        self.assertIn("shared-policy:", actions)
        policy = actions.split("shared-policy:", 1)[1].split("compatible-updates:", 1)[0]
        self.assertIn('patterns: ["legra-ai/github-actions*"]', policy)
        self.assertIn("applies-to: version-updates", policy)
        self.assertNotIn("update-types:", policy)
        self.assertIn("applies-to: security-updates", actions)

    def test_dedicated_merge_identity(self):
        root = Path(__file__).resolve().parents[1]
        path = root / ".github/workflows/dependabot-merge.yml"
        self.assertTrue(path.exists(), "A trusted completed-CI handler is required")
        workflow = path.read_text()
        self.assertNotIn("secrets.RELEASE_WRITER_APP_", workflow)
        self.assertIn("app-id: ${{ secrets.RELEASE_MERGER_APP_ID }}", workflow)
        self.assertIn("private-key: ${{ secrets.RELEASE_MERGER_APP_KEY }}", workflow)
        action = workflow.split("merge-tested-dependabot@", 1)[1]
        self.assertIn("app-id: ${{ secrets.RELEASE_MERGER_APP_ID }}", action)
        self.assertIn("workflow_run:", workflow)
        self.assertNotIn("pull_request_target:", workflow)


if __name__ == "__main__":
    unittest.main()
