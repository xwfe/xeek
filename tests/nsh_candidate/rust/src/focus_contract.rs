fn compact(source: &str) -> String {
    source.chars().filter(|c| !c.is_whitespace()).collect()
}

fn opening<'a>(source: &'a str, marker: &str) -> &'a str {
    let start = source.find(marker).expect("目标控件必须存在");
    let source = &source[start..];
    let mut braces = 0;
    for (index, ch) in source.char_indices() {
        match ch {
            '{' => braces += 1,
            '}' => braces -= 1,
            '>' if braces == 0 => return &source[..index],
            _ => {}
        }
    }
    panic!("目标控件缺少开标签结束符");
}

fn shared_focus(source: &str, marker: &str) {
    let props = opening(source, marker);
    assert!(props.contains("focusStyle={buttonFocus()}"), "{marker} 缺少共享 focusStyle");
    assert!(props.contains("focusVisibleStyle={buttonFocus()}"), "{marker} 缺少共享 focusVisibleStyle");
    let ui = compact(include_str!("../../ui.tsx"));
    let button = opening(&ui, "testID={props.testID}");
    assert!(button.contains("focusStyle={") && button.contains("buttonFocus(primary)"));
    assert!(button.contains("focusVisibleStyle={buttonFocus(primary)}"));
    let helper = ui.split("exportconstbuttonFocus=").nth(1).expect("共享焦点样式必须存在")
        .split(';').next().unwrap();
    assert!(helper.contains("borderWidth:2"));
    assert!(helper.contains("palette().accent") && helper.contains("palette().accentText"));
}

#[test]
fn 导航源码契约回归_不是运行时焦点样式断言() {
    shared_focus(&compact(include_str!("../../App.tsx")), "testID={`tab-${index}`}");
}

#[test]
fn 样本选择器源码契约回归_不是运行时焦点样式断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    for id in ["sample-baseline", "sample-1000", "sample-10000"] {
        shared_focus(&source, &format!("testID=\"{id}\""));
    }
}
