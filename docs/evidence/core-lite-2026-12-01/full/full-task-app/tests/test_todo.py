import unittest
from todo.store import Store

class TodoTest(unittest.TestCase):
    def test_add_and_list(self):
        store = Store()
        store.add("write")
        self.assertEqual([task.title for task in store.list()], ["write"])

    def test_complete(self):
        store = Store()
        task = store.add("write")
        store.complete(task.id)
        self.assertTrue(store.tasks[0].done)

    def test_archive_hides_task(self):
        store = Store()
        task = store.add("write")
        store.archive(task.id)
        self.assertEqual(store.list(), [])

    def test_archive_missing_raises(self):
        with self.assertRaises(KeyError):
            Store().archive(99)

if __name__ == "__main__":
    unittest.main()
