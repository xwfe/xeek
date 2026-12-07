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
fn 导航占位边框源码契约回归_不是运行时位移断言() {
    let source = compact(include_str!("../../App.tsx"));
    let tab = opening(&source, "testID={`tab-${index}`}");
    assert!(tab.contains("borderWidth:2"), "导航常态必须预留 2dp 边框");
    assert!(tab.contains("borderColor:\"transparent\""), "导航常态边框必须透明");
}

#[test]
fn 样本选择器源码契约回归_不是运行时焦点样式断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    for id in ["sample-baseline", "sample-1000", "sample-10000"] {
        shared_focus(&source, &format!("testID=\"{id}\""));
    }
}

fn function_body<'a>(source: &'a str, name: &str) -> &'a str {
    let source = &source[source.find(&format!("function{name}(")).expect("目标函数必须存在")..];
    let start = source.find('{').unwrap();
    let mut depth = 0;
    for (index, ch) in source[start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => { depth -= 1; if depth == 0 { return &source[start..start + index + 1]; } }
            _ => {}
        }
    }
    panic!("目标函数体必须闭合");
}

#[test]
fn 锁库清理待回焦源码契约回归_不是运行时焦点断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    assert!(function_body(&source, "clearUi").contains("returnFocus=\"\";"), "锁库必须丢弃旧来源行");
}

#[test]
fn 全局换查询清理待回焦源码契约回归_不是运行时焦点断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    assert!(function_body(&source, "changeGlobal").contains("returnFocus=\"\";"), "全局换查询必须丢弃旧来源行");
}

#[test]
fn 列表换查询清理待回焦源码契约回归_不是运行时焦点断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    assert!(opening(&source, "testID=\"search\"").contains("onChange={({value})=>changeQuery(value)}"));
    assert!(function_body(&source, "changeQuery").contains("returnFocus=\"\";"));
}

#[test]
fn 翻页同词重搜清理待回焦源码契约回归_不是运行时焦点断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    assert!(function_body(&source, "page").contains("returnFocus=\"\";"), "翻页或列表同词重搜必须丢弃旧回焦请求");
}

#[test]
fn 全局同词重搜清理待回焦源码契约回归_不是运行时焦点断言() {
    let source = compact(include_str!("../../VaultPanel.tsx"));
    assert!(function_body(&source, "searchGlobal").contains("returnFocus=\"\";"), "全局同词重搜或分页必须丢弃旧回焦请求");
}
