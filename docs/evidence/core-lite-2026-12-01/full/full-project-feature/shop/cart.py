from .pricing import subtotal

DISCOUNT_COUPONS = {"SAVE10": 0.9}


def total(items, coupon=None):
    amount = subtotal(items)
    rate = DISCOUNT_COUPONS.get(coupon)
    if rate is None:
        return amount
    # 先乘整数再除，避免浮点误差（例：25 * 0.9 不保证等于 22.5）
    return amount * round(rate * 10) / 10
