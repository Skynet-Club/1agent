def total_value(store):
    """库存总价值：所有物品的 数量 × 单价 之和。"""
    return sum(item.qty * item.price for item in store.items)
