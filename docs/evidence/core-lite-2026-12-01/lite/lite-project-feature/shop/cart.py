from .pricing import subtotal

SAVE10 = "SAVE10"
DISCOUNTS = {SAVE10: 0.10}


def total(items, coupon=None):
    amount = subtotal(items)
    rate = DISCOUNTS.get(coupon, 0.0)
    if not rate:
        return amount
    return amount * (1 - rate)
