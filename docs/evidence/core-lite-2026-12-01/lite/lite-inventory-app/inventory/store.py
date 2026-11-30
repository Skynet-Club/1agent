from .models import Item

class Store:
    def __init__(self):
        self.items = []
        self.next_id = 1

    def add(self, name, qty, price):
        item = Item(self.next_id, name, qty, price)
        self.next_id += 1
        self.items.append(item)
        return item

    def restock(self, item_id, qty):
        for item in self.items:
            if item.id == item_id:
                item.qty += qty
                return item
        raise KeyError(item_id)

    def sell(self, item_id, qty):
        for item in self.items:
            if item.id == item_id:
                if qty < 0:
                    raise ValueError("qty must be non-negative")
                if qty > item.qty:
                    raise ValueError("not enough stock for item %r" % (item.name,))
                item.qty -= qty
                return item
        raise KeyError(item_id)

    def low_stock(self, threshold=5):
        return [item for item in self.items if item.qty <= threshold]
