package dev.keex.talkbackisolate;

import android.app.Activity;
import android.graphics.Rect;
import android.os.Bundle;
import android.util.Log;
import android.view.View;
import android.view.ViewGroup;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.EditText;
import com.longbridge.nsh.NshComponent;
import com.longbridge.nsh.NshComponentContext;
import com.longbridge.nsh.NshView;
import java.util.Collections;
import org.json.JSONObject;

public final class IsolationActivity extends Activity {
    private NshView view;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setDecorFitsSystemWindows(false);
        view = new NshView(this);
        if (!view.setGrantedCapabilities("{}")) throw new IllegalStateException("capabilities");
        String variant = getIntent().getStringExtra("variant");
        if ("host-no-focus".equals(variant)) {
            view.setFocusableInTouchMode(false);
            view.setFocusable(false);
        }
        if ("host-no-a11y".equals(variant)) {
            view.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        }
        view.registerComponent("keex.repro.editor", NativeEditor::new);
        view.setParams(Collections.singletonMap("variant", variant));
        setContentView(view);
        view.getViewTreeObserver().addOnGlobalLayoutListener(() -> dump(view));
        if (!view.loadAssetBundle("nsh")) throw new IllegalStateException("bundle");
    }

    private void dump(View v) {
        AccessibilityNodeInfo info = v.createAccessibilityNodeInfo();
        Rect bounds = new Rect();
        info.getBoundsInScreen(bounds);
        JSONObject node = new JSONObject();
        try {
            node.put("nativeClass", v.getClass().getName());
            node.put("class", info.getClassName());
            node.put("id", info.getViewIdResourceName());
            node.put("bounds", bounds.toShortString());
            node.put("contentDescription", String.valueOf(info.getContentDescription()));
            node.put("text", String.valueOf(info.getText()));
            node.put("importantMode", v.getImportantForAccessibility());
            node.put("importantForAccessibility", info.isImportantForAccessibility());
            node.put("screenReaderFocusable", v.isScreenReaderFocusable());
            node.put("focusable", info.isFocusable());
            Log.i("K107_TREE", node.toString());
        } catch (org.json.JSONException e) {
            throw new IllegalStateException(e);
        }
        if (v instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) v;
            for (int i = 0; i < group.getChildCount(); i++) dump(group.getChildAt(i));
        }
    }

    @Override
    protected void onDestroy() {
        view.destroy();
        super.onDestroy();
    }

    private static final class NativeEditor implements NshComponent {
        private final EditText edit;

        NativeEditor(NshComponentContext context) {
            edit = new EditText(context.getContext());
            edit.setSingleLine(true);
            edit.setHint("用户名");
        }

        @Override public View view() { return edit; }
        @Override public void setProp(String name, Object value) {}
    }
}
