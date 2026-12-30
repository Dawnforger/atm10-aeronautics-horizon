#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_block_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD_ID"));
        assert_eq!(BLOCK_IDS.len(), 7);
        for id in BLOCK_IDS {
            assert!(is_valid_id(id), "invalid block id: {id}");
        }
    }

    #[test]
    fn coin_values_match_upstream() {
        assert_eq!(Coin::Spur.value(), 1);
        assert_eq!(Coin::Bevel.value(), 8);
        assert_eq!(Coin::Sprocket.value(), 16);
        assert_eq!(Coin::Cog.value(), 64);
        assert_eq!(Coin::Crown.value(), 512);
        assert_eq!(Coin::Sun.value(), 4096);

        assert_eq!(Coin::Cog.rarity(), Rarity::Uncommon);
        assert_eq!(Coin::Crown.rarity(), Rarity::Rare);
        assert_eq!(Coin::Sun.rarity(), Rarity::Epic);
        assert_eq!(Coin::Spur.rarity(), Rarity::Common);

        assert_eq!(Coin::Spur.glyph(), '\u{f011}');
        assert_eq!(Coin::Sun.glyph(), '\u{f016}');
    }

    #[test]
    fn coin_conversion_and_breakdown() {
        assert_eq!(Coin::Cog.to_spurs(3), 192);
        assert_eq!(Coin::Cog.convert(200), (3, 8));
        assert_eq!(Coin::Spur.convert(42), (42, 0));

        assert_eq!(Coin::closest(1), Coin::Spur);
        assert_eq!(Coin::closest(12), Coin::Sprocket); // tie between 8 and 16 -> higher wins
        assert_eq!(Coin::closest(500), Coin::Crown);
        assert_eq!(Coin::closest(99999), Coin::Sun);

        // 4096 + 512 + 64 + 16 + 8 + 3 = 4699
        let bd = Coin::breakdown(4699);
        assert_eq!(
            bd,
            [
                (Coin::Sun, 1),
                (Coin::Crown, 1),
                (Coin::Cog, 1),
                (Coin::Sprocket, 1),
                (Coin::Bevel, 1),
                (Coin::Spur, 3),
            ]
        );
        assert_eq!(format_spurs(0), "0 Spurs");
        assert_eq!(format_spurs(576), "1 Crown, 1 Cog");
        assert_eq!(format_spurs_in_coin(200, Coin::Cog), "3 Cogs + 8 Spurs (200¤)");
        assert_eq!(format_number(1_073_741_823), "1,073,741,823");
    }

    #[test]
    fn coin_lookup_case_insensitive_and_plural() {
        assert_eq!(Coin::from_item_id("numismatics:cog"), Some(Coin::Cog));
        assert_eq!(Coin::from_name("CROWN"), Some(Coin::Crown));
        assert_eq!(Coin::from_name("suns"), Some(Coin::Sun));
        assert_eq!(Coin::from_name("diamond"), None);
    }

    #[test]
    fn parse_all_48_card_items() {
        let mut count = 0;
        for color in DYE_COLORS {
            for (suffix, expected) in [
                ("_card", CardKind::BankCard),
                ("_id_card", CardKind::IdCard),
                ("_authorized_card", CardKind::AuthorizedCard),
            ] {
                let id = format!("numismatics:{color}{suffix}");
                let parsed = parse_card_item(&id);
                assert_eq!(parsed, Some((expected, color)), "failed for {id}");
                count += 1;
            }
        }
        assert_eq!(count, 48);
        assert_eq!(parse_card_item("numismatics:banking_guide"), None);
        assert_eq!(parse_card_item("numismatics:cog"), None);
    }

    #[test]
    fn bank_account_overflow_and_deduct() {
        let mut acc = BankAccount::new(1, AccountType::Player);
        acc.deposit(MAX_STANDARD_BALANCE);
        assert_eq!(acc.balance, MAX_STANDARD_BALANCE as u32);
        assert_eq!(acc.additional_balance, 0);

        acc.deposit(500);
        assert_eq!(acc.balance, MAX_STANDARD_BALANCE as u32);
        assert_eq!(acc.additional_balance, 500);
        assert_eq!(acc.total_balance(), MAX_STANDARD_BALANCE + 500);

        assert!(acc.deduct(1000, false));
        assert_eq!(acc.balance, (MAX_STANDARD_BALANCE - 500) as u32);
        assert_eq!(acc.additional_balance, 0);

        assert!(!acc.deduct(MAX_STANDARD_BALANCE, false));
        assert_eq!(acc.total_balance(), MAX_STANDARD_BALANCE - 500);

        // force drain clamps to zero and returns true
        assert!(acc.deduct(u64::MAX, true));
        assert_eq!(acc.total_balance(), 0);
    }

    #[test]
    fn sub_account_limits_and_authorization() {
        let mut acc = BankAccount::new(1, AccountType::BlazeBanker);
        acc.deposit(1000);
        let sub_id = acc.add_sub_account(99, "Fuel");
        let sub = acc.sub_accounts.get_mut(&sub_id).unwrap();
        sub.trust_list.insert(42);
        sub.total_limit.set_limit(Some(200), true);

        // Untrusted player rejected
        assert!(acc.spend_sub_account(sub_id, 77, false, 50, false).is_err());
        // Automation rejected in TrustedPlayers mode
        assert!(acc.spend_sub_account(sub_id, 42, true, 50, false).is_err());
        // Trusted player succeeds within limit
        assert!(acc.spend_sub_account(sub_id, 42, false, 150, false).is_ok());
        assert_eq!(acc.total_balance(), 850);
        // Exceeding limit fails
        assert!(acc.spend_sub_account(sub_id, 42, false, 100, false).is_err());
        assert_eq!(acc.total_balance(), 850);
        // Switch to TrustedAutomation
        acc.sub_accounts.get_mut(&sub_id).unwrap().auth_type = AuthorizationType::TrustedAutomation;
        acc.sub_accounts.get_mut(&sub_id).unwrap().total_limit.reset_spent();
        assert!(acc.spend_sub_account(sub_id, 0, true, 100, false).is_ok());
        assert_eq!(acc.total_balance(), 750);
        // Remove sub-account
        assert!(acc.remove_sub_account(sub_id).is_some());
        assert!(acc.spend_sub_account(sub_id, 42, true, 1, false).is_err());
    }

    #[test]
    fn ledger_transfer_and_serialization_roundtrip() {
        let mut ledger = BankLedger::new();
        ledger.pay(1, 500);
        ledger.pay(2, 100);
        assert!(ledger.transfer(1, 2, 200).is_ok());
        assert_eq!(ledger.balance_of(1), 300);
        assert_eq!(ledger.balance_of(2), 300);
        assert!(ledger.transfer(1, 2, 999).is_err());
        assert_eq!(ledger.pay_all(&[1, 2, 3], 50), 3);
        assert_eq!(ledger.balance_of(3), 50);

        ledger.toggle_admin_mode(1);
        let banker = ledger.get_or_create_banker("minecraft:overworld", [10, 64, -5], Some(1));
        ledger.pay(banker, 4096);
        let sub_id = ledger.alloc_sub_id(banker);
        ledger.accounts.get_mut(&banker).unwrap().label = Some("Rail Corp".into());
        ledger
            .accounts
            .get_mut(&banker)
            .unwrap()
            .add_sub_account(sub_id, "Ticket Booth");
        ledger.depositors.insert(
            ("minecraft:overworld".into(), [1, 64, 1]),
            DepositorState::new(true, Some(1)),
        );
        let mut ven = VendorState::new(false, Some(1));
        ven.selling_item = Some("minecraft:diamond".into());
        ven.stock = 12;
        ledger.vendors.insert(("minecraft:overworld".into(), [2, 64, 1]), ven);
        let mut sale = SalepointState::new(Some(1));
        sale.target_pos = Some([5, 64, 5]);
        sale.pending_count = 3;
        ledger.salepoints.insert(("minecraft:overworld".into(), [3, 64, 1]), sale);

        let encoded = ledger.serialize();
        let decoded = BankLedger::deserialize(&encoded).expect("roundtrip failed");
        assert_eq!(ledger, decoded);
    }

    #[test]
    fn depositor_vendor_and_salepoint_rules() {
        let mut dep = DepositorState::new(false, Some(10));
        dep.coin_filter = Coin::Cog;
        assert_eq!(dep.accept_payment(64), Ok(0));
        assert_eq!(dep.accept_payment(100), Ok(36));
        assert!(dep.accept_payment(16).is_err());
        dep.locked = true;
        assert!(dep.accept_payment(64).is_err());

        let mut ven = VendorState::new(false, Some(10));
        ven.selling_item = Some("minecraft:iron_ingot".into());
        ven.selling_count = 4;
        ven.price_spurs = 32;
        ven.stock = 6;
        let r = ven.execute_trade(50, 0, 0).expect("sell trade");
        assert_eq!(r.buyer_delta_spurs, -32);
        assert_eq!(r.seller_delta_spurs, 32);
        assert_eq!(ven.stock, 2);
        assert!(ven.execute_trade(50, 0, 0).is_err()); // out of stock

        ven.mode = VendorMode::Buy;
        let b = ven.execute_trade(0, 100, 4).expect("buy trade");
        assert_eq!(b.buyer_delta_spurs, 32);
        assert_eq!(b.seller_delta_spurs, -32);
        assert_eq!(ven.stock, 6);

        let mut cven = VendorState::new(true, Some(10));
        cven.selling_item = Some("minecraft:diamond".into());
        cven.price_spurs = 64;
        let cr = cven.execute_trade(100, 0, 0).expect("creative sell");
        assert_eq!(cr.seller_delta_spurs, 0);

        let mut sale = SalepointState::new(Some(10));
        sale.pending_count = 0;
        assert_eq!(sale.analog_output(), 0);
        sale.pending_count = 20;
        assert_eq!(sale.analog_output(), 15);
    }

    #[test]
    fn facing_and_command_parsing() {
        assert_eq!(horizontal_facing_from_yaw(0.0), "north");
        assert_eq!(horizontal_facing_from_yaw(90.0), "east");
        assert_eq!(horizontal_facing_from_yaw(180.0), "south");
        assert_eq!(horizontal_facing_from_yaw(270.0), "west");
        assert_eq!(horizontal_facing_from_yaw(-90.0), "west");

        assert_eq!(
            parse_command_action(&["numismatics", "pay"], Some(5), Some("crown"), None),
            Some(CommandAction::Pay {
                amount: 5,
                coin: Coin::Crown
            })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "withdraw"], Some(10), None, None),
            Some(CommandAction::Withdraw {
                amount: 10,
                coin: Coin::Spur
            })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "toggle_admin_mode"], None, None, None),
            Some(CommandAction::ToggleAdminMode)
        );
        assert_eq!(
            parse_command_action(&["numismatics", "pay"], Some(-1), Some("spur"), None),
            None
        );
        assert_eq!(
            parse_command_action(&["other"], None, None, None),
            None
        );
    }

    #[test]
    fn subaccount_and_machine_command_parsing() {
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "add"], None, None, Some("shop")),
            Some(CommandAction::SubAccountAdd { label: "shop".into() })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "add"], None, None, Some("   ")),
            None
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "list"], None, None, None),
            Some(CommandAction::SubAccountList)
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "limit"], Some(0), None, Some("shop")),
            Some(CommandAction::SubAccountLimit { label: "shop".into(), limit: 0 })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "limit"], Some(-5), None, Some("shop")),
            None
        );
        assert_eq!(
            parse_command_action(&["numismatics", "bank", "subaccount", "reset"], None, None, Some("shop")),
            Some(CommandAction::SubAccountReset { label: "shop".into() })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "depositor", "price"], Some(2), Some("cog"), None),
            Some(CommandAction::DepositorPrice { amount: 2, coin: Coin::Cog })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "depositor", "coin"], None, Some("crown"), None),
            Some(CommandAction::DepositorCoin { coin: Coin::Crown })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "depositor", "coin"], None, None, None),
            None
        );
        assert_eq!(
            parse_command_action(&["numismatics", "vendor", "price"], Some(0), Some("spur"), None),
            Some(CommandAction::VendorPrice { amount: 0, coin: Coin::Spur })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "vendor", "mode"], None, None, None),
            Some(CommandAction::VendorModeToggle)
        );
        assert_eq!(
            parse_command_action(&["numismatics", "salepoint", "price"], Some(5), Some("bevel"), None),
            Some(CommandAction::SalepointPrice { amount: 5, coin: Coin::Bevel })
        );
        assert_eq!(
            parse_command_action(&["numismatics", "salepoint", "target"], None, None, None),
            Some(CommandAction::SalepointTarget)
        );
    }

    #[test]
    fn ledger_escaping_errors_and_banker_ids() {
        let mut ledger = BankLedger::new();
        let id_a = BankLedger::banker_id_for_pos("minecraft:overworld", [0, 100, 0]);
        let id_b = BankLedger::banker_id_for_pos("minecraft:overworld", [0, 100, 1]);
        let id_c = BankLedger::banker_id_for_pos("minecraft:the_nether", [0, 100, 0]);
        assert_ne!(id_a, id_b);
        assert_ne!(id_a, id_c);
        assert_eq!(id_a >> 124, 0xB);

        // Special characters in labels survive serialize/deserialize roundtrip
        let sub_id = ledger.alloc_sub_id(7);
        let acc = ledger.get_or_create_player(7);
        acc.account_type = AccountType::BlazeBanker;
        acc.label = Some("Rail %20 Booth - 1".into());
        acc.add_sub_account(sub_id, "Ticket % Desk");
        assert!(acc.find_sub_by_label("TICKET % DESK").is_some());

        let raw = ledger.serialize();
        let decoded = BankLedger::deserialize(&raw).expect("roundtrip special chars");
        assert_eq!(decoded, ledger);

        // Malformed lines are rejected cleanly
        assert!(BankLedger::deserialize("bogus line").is_err());
        assert!(BankLedger::deserialize("acc nothex player 0 0 - -").is_err());
        assert!(BankLedger::deserialize("dep minecraft:overworld 0 1 2 0 0 1 invalid_coin - - - -").is_err());
        assert!(BankLedger::deserialize("ven minecraft:overworld 0 1 2 0 bogus_mode 1 1 0 - - - -").is_err());

        // VendorMode toggle symmetry
        assert_eq!(VendorMode::Sell.toggle(), VendorMode::Buy);
        assert_eq!(VendorMode::Buy.toggle(), VendorMode::Sell);
    }

    #[test]
    fn coin_edge_cases_and_salepoint_bounds() {
        assert_eq!(Coin::Sun.to_spurs(u64::MAX), u64::MAX); // saturating
        assert_eq!(format_spurs(4096 + 8 + 1), "1 Sun, 1 Bevel, 1 Spur");
        assert_eq!(format_spurs_in_coin(64, Coin::Cog), "1 Cog (64¤)");
        assert_eq!(format_number(0), "0");
        assert_eq!(format_number(999), "999");
        assert_eq!(format_number(1000), "1,000");

        let mut s = SalepointState::new(Some(1));
        assert_eq!(s.analog_output(), 0);
        s.pending_count = 7;
        assert_eq!(s.analog_output(), 7);
        s.pending_count = 15;
        assert_eq!(s.analog_output(), 15);
        s.pending_count = 999;
        assert_eq!(s.analog_output(), 15);
    }
}
