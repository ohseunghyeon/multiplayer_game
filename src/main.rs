use log::info;
use tokio::net::TcpListener;

// 모듈 선언
mod game;
mod network;
mod server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 로깅 초기화
    env_logger::init();

    // 서버 시작 메시지
    info!("🎮 RPG 게임 서버를 시작합니다!");

    // TCP 리스너 생성 (포트 8080)
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    info!("서버가 127.0.0.1:8080에서 대기 중입니다...");

    // 연결 대기 루프
    loop {
        let (socket, addr) = listener.accept().await?;
        info!("새로운 플레이어 연결: {}", addr);

        // 각 클라이언트를 별도 태스크에서 처리
        tokio::spawn(async move {
            // TODO: 여기서 클라이언트와 통신 처리
            info!("플레이어 {}의 연결이 종료되었습니다", addr);
        });
    }
}
