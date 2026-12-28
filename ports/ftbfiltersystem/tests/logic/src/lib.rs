#[cfg(test)]
#[allow(dead_code)] // Horizon-side constants and helpers are exercised in mod/src/lib.rs
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeMap;

    fn diamond_sword(damage: u32) -> SimpleItem {
        let mut s = SimpleItem::new("minecraft:diamond_sword", 1);
        s.max_stack_size = 1;
        s.damage = damage;
        s.max_damage = 1561;
        s.tags = vec!["minecraft:swords".into()];
        s
    }

    fn apple(count: u32) -> SimpleItem {
        let mut s = SimpleItem::new("minecraft:apple", count);
        s.food_nutrition = 4;
        s.tags = vec!["c:foods".into(), "c:foods/fruit".into()];
        s
    }

    fn oak_log(count: u32) -> SimpleItem {
        let mut s = SimpleItem::new("minecraft:oak_log", count);
        s.is_block = true;
        s.tags = vec!["minecraft:logs".into(), "minecraft:logs_that_burn".into()];
        s
    }

    #[test]
    fn id_and_resource_location_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(SMART_FILTER_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));

        assert_eq!(
            normalize_minecraft_id("stone"),
            Some("minecraft:stone".into())
        );
        assert_eq!(
            normalize_minecraft_id("c:ingots/iron"),
            Some("c:ingots/iron".into())
        );
        assert_eq!(normalize_minecraft_id("a:b:c"), None);
        assert_eq!(normalize_minecraft_id(""), None);

        assert_eq!(
            mod_defaulted_id("item"),
            Some("ftbfiltersystem:item".into())
        );
        assert_eq!(
            mod_defaulted_id("ftbfiltersystem:or"),
            Some("ftbfiltersystem:or".into())
        );
        assert_eq!(mod_defaulted_string("ftbfiltersystem:item"), "item");
        assert_eq!(mod_defaulted_string("other:custom"), "other:custom");
    }

    #[test]
    fn numeric_comparison_all_ops_and_errors() {
        assert!(NumericComparison::parse("=5", false).unwrap().test(5));
        assert!(!NumericComparison::parse("=5", false).unwrap().test(6));
        assert!(NumericComparison::parse("!=5", false).unwrap().test(6));
        assert!(NumericComparison::parse(">5", false).unwrap().test(6));
        assert!(!NumericComparison::parse(">5", false).unwrap().test(5));
        assert!(NumericComparison::parse("<5", false).unwrap().test(4));
        assert!(NumericComparison::parse("<=5", false).unwrap().test(5));
        assert!(NumericComparison::parse(">=5", false).unwrap().test(5));
        assert_eq!(
            NumericComparison::parse(">=50%", true).unwrap().to_string(),
            ">=50%"
        );
        assert!(NumericComparison::parse(">50%", false).is_err());
        assert!(NumericComparison::parse("==5", false).is_err());
        assert!(NumericComparison::parse(">=abc", false).is_err());
        assert!(NumericComparison::parse(">=", false).is_err());
    }

    #[test]
    fn item_mod_block_and_tag_filters() {
        let log = oak_log(16);
        let a = apple(1);
        let air = SimpleItem {
            id: "minecraft:air".into(),
            is_block: true,
            ..SimpleItem::new("minecraft:air", 1)
        };

        assert!(parse_filter("item(oak_log)").unwrap().matches(&log));
        assert!(parse_filter("item(minecraft:oak_log)").unwrap().matches(&log));
        assert!(!parse_filter("item(minecraft:stone)").unwrap().matches(&log));

        assert!(parse_filter("mod(minecraft)").unwrap().matches(&log));
        assert!(!parse_filter("mod(mekanism)").unwrap().matches(&log));

        assert!(parse_filter("block()").unwrap().matches(&log));
        assert!(!parse_filter("block()").unwrap().matches(&a));
        assert!(!parse_filter("block()").unwrap().matches(&air));

        assert!(parse_filter("item_tag(logs)").unwrap().matches(&log));
        assert!(parse_filter("item_tag(c:foods/fruit)").unwrap().matches(&a));
        assert!(!parse_filter("item_tag(c:ingots)").unwrap().matches(&a));
    }

    #[test]
    fn stack_max_stack_food_and_durability_filters() {
        let a = apple(12);
        let sword_full = diamond_sword(0);
        let sword_half = diamond_sword(781); // 780/1561 = 49%

        assert!(parse_filter("stack_size(>=10)").unwrap().matches(&a));
        assert!(!parse_filter("stack_size(>12)").unwrap().matches(&a));
        assert!(parse_filter("max_stack_size(=64)").unwrap().matches(&a));
        assert!(parse_filter("max_stack_size(=1)").unwrap().matches(&sword_full));

        assert!(parse_filter("food_value(=4)").unwrap().matches(&a));
        assert!(parse_filter("food_value(>0)").unwrap().matches(&a));
        assert!(!parse_filter("food_value(>0)").unwrap().matches(&sword_full));

        assert!(parse_filter("durability(=100%)").unwrap().matches(&sword_full));
        assert!(parse_filter("durability(<50%)").unwrap().matches(&sword_half));
        assert!(parse_filter("durability(=780)").unwrap().matches(&sword_half));
        assert!(parse_filter("durability(=0)").unwrap().matches(&a));
        assert!(parse_filter("durability(=0%)").unwrap().matches(&a));
    }

    #[test]
    fn compound_filters_and_or_not_only_one() {
        let a = apple(16);
        let sword = diamond_sword(100);

        // Root is implicit AND
        assert!(parse_filter("item(apple)stack_size(=16)").unwrap().matches(&a));
        assert!(!parse_filter("item(apple)stack_size(=1)").unwrap().matches(&a));

        // Explicit AND / OR
        let f_or = parse_filter("or(item(apple)item(diamond_sword))").unwrap();
        assert!(f_or.matches(&a));
        assert!(f_or.matches(&sword));
        assert!(!f_or.matches(&oak_log(1)));

        let f_and = parse_filter("and(mod(minecraft)food_value(>=4))").unwrap();
        assert!(f_and.matches(&a));
        assert!(!f_and.matches(&sword));

        // NOT
        assert!(parse_filter("not(block())").unwrap().matches(&a));
        assert!(!parse_filter("not(block())").unwrap().matches(&oak_log(1)));
        // Empty NOT returns false (matches upstream NotFilter)
        assert!(!parse_filter("not()").unwrap().matches(&a));
        // NOT rejects >1 child
        assert!(parse_filter("not(item(apple)item(stone))").is_err());

        // ONLY_ONE (XOR over N)
        let xor = parse_filter("only_one(block()food_value(>0)stack_size(=16))").unwrap();
        // apple(16) matches food_value(>0) AND stack_size(=16) -> 2 matches -> false
        assert!(!xor.matches(&a));
        // apple(1) matches only food_value(>0) -> 1 match -> true
        assert!(xor.matches(&apple(1)));
        // sword matches 0 -> false
        assert!(!xor.matches(&sword));
        // log(1) matches only block() -> 1 match -> true
        assert!(xor.matches(&oak_log(1)));
    }

    #[test]
    fn snbt_component_filter_fuzzy_and_strict() {
        let mut item = SimpleItem::new("minecraft:diamond_sword", 1);
        let mut cd = BTreeMap::new();
        cd.insert("tier".into(), SnbtValue::Int(2));
        cd.insert("shiny".into(), SnbtValue::Byte(1));
        item.patch.insert(
            "minecraft:custom_data".into(),
            SnbtValue::Compound(cd),
        );
        item.patch.insert("minecraft:damage".into(), SnbtValue::Int(5));

        // Bare key:value auto-wraps in {}
        let f_bare = parse_filter("component(fuzzy:'minecraft:damage':5)").unwrap();
        assert!(f_bare.matches(&item));

        // Default prefix is fuzzy
        let f_fuzzy =
            parse_filter("component({'minecraft:custom_data':{tier:2,shiny:true}})").unwrap();
        assert!(f_fuzzy.matches(&item));

        // Strict fails when extra component exists
        let f_strict_partial = parse_filter("component(strict:{'minecraft:damage':5})").unwrap();
        assert!(!f_strict_partial.matches(&item));

        // Strict passes on exact match
        let f_strict_exact = parse_filter(
            "component(strict:{'minecraft:damage':5,'minecraft:custom_data':{shiny:1b,tier:2}})",
        )
        .unwrap();
        assert!(f_strict_exact.matches(&item));

        // Unpatched item matches only empty component filter
        let plain = SimpleItem::new("minecraft:stone", 1);
        assert!(parse_filter("component({})").unwrap().matches(&plain));
        assert!(!parse_filter("component({'minecraft:damage':0})").unwrap().matches(&plain));
    }

    #[test]
    fn expression_custom_escaping_and_roundtrip() {
        let f = parse_filter(r"expression(or(item(apple)item(oak_log))/Fruit or Log)").unwrap();
        assert!(f.matches(&apple(1)));
        assert!(f.matches(&oak_log(1)));
        assert!(!f.matches(&diamond_sword(0)));
        assert_eq!(
            format_filter(&f),
            "expression(or(item(apple)item(oak_log))/Fruit or Log)"
        );
        let dumped = format_dump_lines(&f);
        assert_eq!(dumped[0], "Root");
        assert!(dumped[1].contains("Expression Fruit or Log"));

        // Empty expression matches everything (empty Root AND)
        assert!(parse_filter("expression()").unwrap().matches(&apple(1)));

        // Custom filter with optional extra data
        let mut s = SimpleItem::new("mymod:relic", 1);
        s.custom_tags.push(("mymod:rarity".into(), "epic".into()));
        assert!(parse_filter("custom(mymod:rarity/epic)").unwrap().matches(&s));
        assert!(!parse_filter("custom(mymod:rarity/rare)").unwrap().matches(&s));
        assert_eq!(
            format_filter(&parse_filter("custom(mymod:rarity/epic)").unwrap()),
            "custom(mymod:rarity/epic)"
        );

        // Escaped parentheses inside filter arg
        let escaped = parse_filter(r"custom(mymod:check/a\(b\))").unwrap();
        assert_eq!(escaped.string_arg(), "custom(mymod:check/a(b))");
        match escaped {
            Filter::Root(children) => {
                assert_eq!(children[0].string_arg(), "mymod:check/a(b)");
            }
            _ => panic!("expected root"),
        }

        // Fully qualified built-in filter id normalizes cleanly
        let f_fq = parse_filter("ftbfiltersystem:and(ftbfiltersystem:item(stone))").unwrap();
        assert_eq!(format_filter(&f_fq), "and(item(minecraft:stone))");
    }

    #[test]
    fn parse_errors_rejected() {
        assert!(parse_filter("unknown_filter(abc)").is_err());
        assert!(parse_filter("item(bad id!)").is_err());
        assert!(parse_filter("item_tag(bad::tag)").is_err());
        assert!(parse_filter("item(stone").is_err());
        assert!(parse_filter("(stone)").is_err());
        assert!(parse_filter("garbage").is_err());
        assert!(parse_filter("component({unclosed:1)").is_err());
    }

    #[test]
    fn lru_filter_cache_eviction_and_clear() {
        let mut cache = FilterCache::new(2);
        assert!(cache.is_empty());
        assert!(cache.get_or_parse("item(stone)").is_ok());
        assert!(cache.get_or_parse("item(dirt)").is_ok());
        assert_eq!(cache.len(), 2);

        // Touch stone so dirt becomes LRU
        assert!(cache.get_or_parse("item(stone)").is_ok());
        // Insert sand -> evicts dirt
        assert!(cache.get_or_parse("item(sand)").is_ok());
        assert_eq!(cache.len(), 2);

        // Negative caching
        assert!(cache.get_or_parse("bad_filter()").is_err());
        assert_eq!(cache.len(), 2);
        assert!(cache.get_or_parse("bad_filter()").is_err());

        cache.clear();
        assert!(cache.is_empty());
    }
}
