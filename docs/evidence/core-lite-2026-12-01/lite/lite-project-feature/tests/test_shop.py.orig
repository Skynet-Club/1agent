import unittest
from shop.cart import total

class ShopTest(unittest.TestCase):
    def test_total_without_coupon(self):
        self.assertEqual(total([(10, 2), (5, 1)]), 25)
    def test_save10(self):
        self.assertEqual(total([(10, 2), (5, 1)], "SAVE10"), 22.5)

if __name__ == "__main__":
    unittest.main()
