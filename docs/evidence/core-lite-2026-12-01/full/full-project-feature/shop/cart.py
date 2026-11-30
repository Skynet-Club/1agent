from .pricing import subtotal

SAVE10 = "SAVE10"


def total(items, coupon=None):
    amount = subtotal(items)
    if coupon == SAVE10:
        return amount * 0.9
    return amount
