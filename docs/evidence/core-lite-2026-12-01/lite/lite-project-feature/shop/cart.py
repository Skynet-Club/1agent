from .pricing import subtotal

def total(items, coupon=None):
    base = subtotal(items)
    if coupon == "SAVE10":
        return base * 0.9
    return base
