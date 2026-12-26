package com.ccrstech.openandroiddex.launcher;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

import android.app.Activity;
import android.util.SparseIntArray;
import android.view.View;
import android.view.ViewGroup;

import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.Robolectric;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.android.controller.ActivityController;
import org.robolectric.annotation.Config;
import org.robolectric.annotation.GraphicsMode;
import org.robolectric.annotation.LooperMode;
import org.robolectric.util.ReflectionHelpers;
import org.robolectric.util.ReflectionHelpers.ClassParameter;

/**
 * Every window of ours keeps its content below the bar CaptionService draws
 * over its top.
 *
 * On One UI 17 (S25 Ultra) our own windows get no caption window of their
 * own, so the bar is drawn on the app window, and the window daemon's strip
 * publishes no captionBar inset: the first 40 px of each window sat under the
 * bar (the desktop's Settings showed "DeX Settings" cut in half). Each window
 * here is built, a bar is reported over its task the way CaptionService
 * reports one, and its page must move down by exactly the bar and back up
 * when the bar goes.
 */
@RunWith(RobolectricTestRunner.class)
@LooperMode(LooperMode.Mode.PAUSED)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = 34, qualifiers = "w1280dp-h800dp-mdpi",
        shadows = {DeskDisplayShadow.class, DeskGpuShadow.class},
        instrumentedPackages = {"com.ccrstech.openandroiddex.launcher"})
public class DesktopBarRoomTest {

    @Before
    public void phone() {
        DeskTestKit.phone();
        DeskGpuShadow.available = true;
    }

    @After
    public void down() {
        reportBars(null);           // static: a failed test must not leave a bar behind
    }

    private static void reportBars(SparseIntArray over) {
        ReflectionHelpers.callStaticMethod(OwnWindows.class, "barsOver",
                ClassParameter.from(SparseIntArray.class, over));
    }

    private static SparseIntArray bar(int taskId, int px) {
        SparseIntArray over = new SparseIntArray();
        over.put(taskId, px);
        return over;
    }

    private static int topOf(View v) {
        int[] at = new int[2];
        v.getLocationInWindow(at);
        return at[1];
    }

    /** What the window set as its content: its top is where the window's page starts. */
    private static View page(Activity a) {
        ViewGroup content = a.findViewById(android.R.id.content);
        assertNotNull(a.getClass().getSimpleName() + " has content", content);
        assertTrue(a.getClass().getSimpleName() + " has content", content.getChildCount() > 0);
        return content.getChildAt(0);
    }

    private void keepsClear(Class<? extends Activity> k) throws Exception {
        ActivityController<? extends Activity> c = Robolectric.buildActivity(k).setup();
        DeskTestKit.settle(600);
        Activity a = c.get();
        assertFalse(k.getSimpleName() + " stayed open", a.isFinishing());
        View page = page(a);
        int bare = topOf(page);

        reportBars(bar(a.getTaskId() + 1, 40));
        DeskTestKit.settle(200);
        assertEquals(k.getSimpleName() + ": another window's bar leaves this one alone", bare, topOf(page));

        reportBars(bar(a.getTaskId(), 40));
        DeskTestKit.settle(200);
        assertEquals(k.getSimpleName() + ": the page starts below the bar", bare + 40, topOf(page));

        reportBars(null);                              // the service went: no bar
        DeskTestKit.settle(200);
        assertEquals(k.getSimpleName() + ": back up when the bar goes", bare, topOf(page));

        c.pause().stop().destroy();
        reportBars(bar(a.getTaskId(), 40));            // reaches no closed window
        DeskTestKit.settle(100);
    }

    @Test
    public void desktopSettings_startsBelowTheBar() throws Exception {
        keepsClear(SettingsActivity.class);
    }

    @Test
    public void taskManager_startsBelowTheBar() throws Exception {
        keepsClear(TaskManagerActivity.class);
    }

    @Test
    public void fileTransfer_startsBelowTheBar() throws Exception {
        keepsClear(FileTransferActivity.class);
    }

    /**
     * A window opened while its task already has a bar hears no new report:
     * the desktop's Settings recreates itself for a theme change, and the new
     * one must start below the bar all the same.
     */
    @Test
    public void desktopSettings_recreatedUnderABar_startsBelowIt() throws Exception {
        ActivityController<SettingsActivity> c = Robolectric.buildActivity(SettingsActivity.class).setup();
        DeskTestKit.settle(600);
        int bare = topOf(page(c.get()));
        reportBars(bar(c.get().getTaskId(), 40));
        DeskTestKit.settle(200);
        c.recreate();
        DeskTestKit.settle(600);
        assertEquals(bare + 40, topOf(page(c.get())));
        c.pause().stop().destroy();
    }
}
