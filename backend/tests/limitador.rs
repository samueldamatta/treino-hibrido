use std::time::Duration;

use treino_hibrido::limitador::Limitador;

const BLOQUEIO: Duration = Duration::from_secs(15 * 60);

fn falhar(l: &Limitador, vezes: u32) {
    for _ in 0..vezes {
        l.registrar_falha();
    }
}

#[tokio::test(start_paused = true)]
async fn blocks_after_max_failures() {
    let l = Limitador::new(5, BLOQUEIO);

    falhar(&l, 4);
    assert!(!l.bloqueado());

    falhar(&l, 1);
    assert!(l.bloqueado());
}

#[tokio::test(start_paused = true)]
async fn unblocks_after_the_block_window() {
    let l = Limitador::new(5, BLOQUEIO);
    falhar(&l, 5);

    tokio::time::advance(BLOQUEIO - Duration::from_secs(1)).await;
    assert!(l.bloqueado());

    tokio::time::advance(Duration::from_secs(1)).await;
    assert!(!l.bloqueado());
}

#[tokio::test(start_paused = true)]
async fn failures_count_from_zero_after_unblocking() {
    let l = Limitador::new(5, BLOQUEIO);
    falhar(&l, 5);
    tokio::time::advance(BLOQUEIO).await;

    falhar(&l, 4);
    assert!(!l.bloqueado());
}

#[tokio::test(start_paused = true)]
async fn success_resets_the_failure_count() {
    let l = Limitador::new(5, BLOQUEIO);
    falhar(&l, 4);

    l.registrar_sucesso();
    falhar(&l, 4);

    assert!(!l.bloqueado());
}
