@Service
class OrderService {
    String status = "ready";

    Object accept(@Check(OrderInput.class) Object order) {
        return order;
    }
}
