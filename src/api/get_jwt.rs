// 1.1 JWT
// 生成JWT
use p256::ecdsa::SigningKey;
use p256::ecdsa::VerifyingKey;
use once_cell::sync::Lazy;
use base64::engine::general_purpose::URL_SAFE;
use base64::Engine;
use rand::rngs::OsRng;

#[derive(Debug)]
pub struct jwt{
    pub signing_key: SigningKey,
    pub verify_key: VerifyingKey,
    pub kty: String,
    pub x_b64: String,
    pub y_b64: String,
    pub crv: String,
    pub d_b64: String,
}

// 每次访问jwt结构体只需要访问这个静态常量即可
pub static jwt_instance: Lazy<jwt> = Lazy::new(get_jwt);

fn get_jwt() -> jwt {
    // 生成 P-256 私钥
    let signing_key = SigningKey::random(&mut OsRng);
    // 根据私钥生成公钥
    let verify_key = signing_key.verifying_key().clone();

    // 获取椭圆曲线点
    let encoded_point = verify_key.to_encoded_point(false);

    // x, y 坐标
    let x = encoded_point.x().unwrap();
    let y = encoded_point.y().unwrap();

    // d（私钥）
    let d = signing_key.to_bytes();

    // base64url 编码
    let x_b64 = URL_SAFE.encode(x);
    let y_b64 = URL_SAFE.encode(y);
    let d_b64 = URL_SAFE.encode(d);

    let jwt = jwt {
        signing_key,
        verify_key,
        kty: "EC".to_string(),
        x_b64,
        y_b64,
        crv: "P-256".to_string(),
        d_b64,
    };
    return jwt;
}