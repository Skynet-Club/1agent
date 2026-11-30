from .pricing import subtotal

SAVE10_RATE = 0.9

def total(items, coupon=None):
    amount = subtotal(items)
    if coupon == "SAVE10":
        return amount * SAVE10_RATE
    return amount
