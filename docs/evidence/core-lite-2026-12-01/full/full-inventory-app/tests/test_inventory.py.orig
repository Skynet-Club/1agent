import unittest
from inventory.store import Store
from inventory.report import total_value

class InventoryTest(unittest.TestCase):
    def test_restock_increases(self):
        store = Store()
        item = store.add("pen", 2, 3)
        store.restock(item.id, 5)
        self.assertEqual(item.qty, 7)

    def test_sell_decreases(self):
        store = Store()
        item = store.add("pen", 10, 3)
        store.sell(item.id, 4)
        self.assertEqual(item.qty, 6)

    def test_sell_too_many_raises(self):
        store = Store()
        item = store.add("pen", 2, 3)
        with self.assertRaises(ValueError):
            store.sell(item.id, 5)
        self.assertEqual(item.qty, 2)

    def test_low_stock_includes_boundary(self):
        store = Store()
        store.add("pen", 5, 3)
        store.add("book", 6, 10)
        self.assertEqual([item.name for item in store.low_stock(5)], ["pen"])

    def test_total_value(self):
        store = Store()
        store.add("pen", 2, 3)
        store.add("book", 1, 10)
        self.assertEqual(total_value(store), 16)

if __name__ == "__main__":
    unittest.main()
