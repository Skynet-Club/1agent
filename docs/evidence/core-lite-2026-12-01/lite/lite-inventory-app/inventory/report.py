def total_value(store):
    return sum(item.qty * item.price for item in store.items)

