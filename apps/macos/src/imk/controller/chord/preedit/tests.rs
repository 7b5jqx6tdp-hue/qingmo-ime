//! 原生客户端探针：临时字母始终替换同一段 marked text，取消不提交原始字母。

use std::cell::RefCell;

use objc2::{AnyThread, DefinedClass, define_class, msg_send, rc::Retained};
use objc2_foundation::{NSNotFound, NSObject, NSObjectProtocol, NSRange, NSString};

use super::{pending as write_pending, restore};
use crate::imk::controller::chord::ChordState;

fn pending(client: TextClient<'_>, stable: &str, raw: &str) {
    write_pending(&RefCell::new(ChordState::default()), client, stable, raw);
}
use crate::imk::TextClient;
use qingjian_core::{Engine, ShuangpinScheme};
use qingjian_dictionary::Dictionary;

define_class!(
    // SAFETY: NSObject 允许子类化；探针只在创建它的测试线程使用。
    #[unsafe(super(NSObject))]
    #[ivars = RefCell<(String, Vec<String>, Vec<String>, Vec<usize>)>]
    struct MarkedProbe;

    impl MarkedProbe {
        #[unsafe(method(setMarkedText:selectionRange:replacementRange:))]
        fn marked(&self, text: &NSString, selection: NSRange, replacement: NSRange) {
            assert_eq!(replacement, NSRange::new(NSNotFound as usize, 0));
            let mut state = self.ivars().borrow_mut();
            state.0 = text.to_string();
            state.1.push(text.to_string());
            state.3.push(selection.location);
        }

        #[unsafe(method(insertText:replacementRange:))]
        fn insert(&self, text: &NSString, replacement: NSRange) {
            assert_eq!(replacement, NSRange::new(NSNotFound as usize, 0));
            let mut state = self.ivars().borrow_mut();
            state.0.clear();
            state.2.push(text.to_string());
        }
    }
    unsafe impl NSObjectProtocol for MarkedProbe {}
);

impl MarkedProbe {
    fn new() -> Retained<Self> {
        let object = Self::alloc().set_ivars(RefCell::default());
        // SAFETY: NSObject 的指定初始化。
        unsafe { msg_send![super(object), init] }
    }
}

#[test]
fn segmented_raw_keys_and_cursor_reach_the_native_client() {
    let mut engine = Engine::new(Dictionary::parse("如图所示\tru tu suo shi\t9000\n").unwrap());
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    engine.set_shuangpin_raw_preedit(true);
    engine.set_input("rutusoui");
    let query = engine.query().unwrap();
    let (marked, cursor) = engine.shuangpin_key_preedit().unwrap();
    assert_eq!((marked.as_str(), cursor), ("ru'tu'so'ui", 11));
    assert_eq!(query.marked_text(), marked);
    let probe = MarkedProbe::new();
    let client = TextClient::new(&probe);
    client.set_marked_text(&query.marked_text(), query.marked_cursor());
    pending(client, &marked, "j");
    restore(client, &marked, cursor, true);
    let state = probe.ivars().borrow();
    assert_eq!(state.0, "ru'tu'so'ui");
    assert_eq!(state.3, [11, 12, 11]);
    assert!(state.2.is_empty());
    assert_eq!(engine.composition().text(), "rutusoui");
}

#[test]
fn pending_keys_and_final_commit_share_one_native_marked_region() {
    let probe = MarkedProbe::new();
    let client = TextClient::new(&probe);
    pending(client, "", "g");
    assert_eq!(probe.ivars().borrow().0, "g");
    assert!(probe.ivars().borrow().2.is_empty());
    pending(client, "", "ge");
    client.set_marked_text("ge", 2);
    client.insert_text("各");
    let state = probe.ivars().borrow();
    assert!(state.0.is_empty());
    assert_eq!(state.1, ["g", "ge", "ge"]);
    assert_eq!(state.2, ["各"]);
}

#[test]
fn cancel_restores_existing_composition_without_committing_provisional_letters() {
    let probe = MarkedProbe::new();
    let client = TextClient::new(&probe);
    pending(client, "ni", "ge");
    assert_eq!(probe.ivars().borrow().0, "nige");
    restore(client, "ni", 2, true);
    assert_eq!(probe.ivars().borrow().0, "ni");
    pending(client, "", "v");
    restore(client, "", 0, true);
    assert!(probe.ivars().borrow().0.is_empty());
    pending(client, "ni", "g");
    restore(client, "ni", 2, false);
    assert!(probe.ivars().borrow().0.is_empty());
    assert!(probe.ivars().borrow().2.is_empty());
}
