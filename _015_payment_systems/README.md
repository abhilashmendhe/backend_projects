# 💳 Payment Systems

Working on payment systems. Currently trying to understand the high level system design concepts about it.

---

## 🛠 Tech Stack
* Rust
* Python
<!-- * Actix Web
* SQLx
* PostgreSQL
* gRPC -->

---

## ⚙️ Architecture

<p style="text-align: center;">
<img src="images/hld1.png" 
    alt="Payments Design HLD"
    style="float: left; margin-top: 20px;"
/>
    <em>Fig. 1 HLD of Payments Service</em>
</p>


--- 

## API Endpoints

### Payment Routes
| Method | Endpoint | Description | Protected |
|--------|----------|-------------|-----------|
| `POST` | `/v1/payments/init`    | Initiate payment | ✅ |
| `POST` | `/v1/payments/session` | Creating a payment session  | ✅ |
| `POST` | `/v1/checkout/pay`     | Actual request to make the payment | ✅ |
| `GET`  | `/v1/payments/{:pid}`  | Get payment info to track the transaction info | ✅ |

---

## References

1. <a id="ref-1"></a> bytebytego.com (Gergely Orosz) - *[Designing a Payment System](https://newsletter.pragmaticengineer.com/p/designing-a-payment-system)*

2. <a id="ref-2"></a> [InterviewWithBunny](https://www.youtube.com/@InterviewWithBunny) - *[System Design 17: Design Payment Gateway ](https://www.youtube.com/watch?v=7EnqCwQOddY)* 

3. <a id="ref-3"></a> sweetcodey.com - *[Payment Processing System Design](https://sweetcodey.com/free-resources/system-design/payment-system/#initiate)*

4. <a id="ref-4"></a> systemdesignschool.io - *[Design a Payment System
](https://systemdesignschool.io/problems/payment-system/solution)*