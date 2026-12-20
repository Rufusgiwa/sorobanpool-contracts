#![allow(unused_imports)]
use scenarios::*;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::Address;
use sp_common::types::{PoolState, Role};

/// Contract error code of a failed `try_*` call.
#[allow(unused_macros)]
macro_rules! code {
    ($call:expr) => {
        $call.err().and_then(|r| r.ok()).map(|e| e.get_code())
    };
}

#[test]
fn refunds_pending_only_goes_down_once_the_pool_is_settled() {
    let c = setup();
    let pool = c.pool(0);
    let members = c.fill_standard(pool);
    c.deliver(pool, 400); // 20 units short, so allocation has to run first
    c.advance(48 * 3600);
    assert!(c.gb.allocate_shortfall(&pool, &10));
    c.gb.settle(&pool);

    let (mut last_members, mut last_amount) = c.gb.refunds_pending(&pool);
    assert!(last_members > 0 && last_amount > 0);

    // Alternate keeper pages of one member and individual claims.
    for (i, member) in members.iter().enumerate() {
        c.gb.push_refunds(&pool, &1);
        let (m, a) = c.gb.refunds_pending(&pool);
        assert!(m <= last_members && a <= last_amount, "after push {i}");
        (last_members, last_amount) = (m, a);

        let _ = c.gb.try_claim_refund(member, &pool);
        let (m, a) = c.gb.refunds_pending(&pool);
        assert!(m <= last_members && a <= last_amount, "after claim {i}");
        (last_members, last_amount) = (m, a);
    }
    c.gb.push_refunds(&pool, &50);
    let (m, a) = c.gb.refunds_pending(&pool);
    assert!(m <= last_members && a <= last_amount);
    assert_eq!(c.gb.refunds_pending(&pool), (0, 0));
}
