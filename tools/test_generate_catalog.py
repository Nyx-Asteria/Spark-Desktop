import unittest
from generate_catalog import legacy_projection

class LegacyProjectionTests(unittest.TestCase):
    def test_native_framework_excluded(self):
        self.assertIsNone(legacy_projection({"framework":{"id":"nemesis"},"packages":[{"id":"nemesis"}]}))
    def test_nemesis_only_catalog_excluded(self):
        self.assertIsNone(legacy_projection({"packages":[{"id":"n","compatibleFrameworks":[{"id":"nemesis"}]}]}))
    def test_split_keeps_hmg_wrapper(self):
        m={"packages":[{"id":"h","compatibleFrameworks":[{"id":"hmgapi"}]},{"id":"n","compatibleFrameworks":[{"id":"nemesis"}]}],"distribution":[{"assetPattern":"h-nemesis-usb.zip","packages":["h"],"format":"wrapper"},{"assetPattern":"n.zip","packages":["n"],"format":"standalone"}]}
        result=legacy_projection(m)
        self.assertEqual([p["id"] for p in result["packages"]],["h"])
        self.assertEqual(len(result["distribution"]),1)
    def test_catalog_only_hmg_retained(self):
        self.assertIsNotNone(legacy_projection({"packages":[{"id":"h","compatibleFrameworks":[{"id":"hmgapi"}]}],"distribution":[]}))
    def test_default_compatibility(self):
        self.assertIsNone(legacy_projection({"defaults":{"compatibleFrameworks":[{"id":"nemesis"}]},"packages":[{"id":"n"}]}))

if __name__ == "__main__":
    unittest.main()
