import {setImmediate} from 'node:timers';
import test from 'node:test';
import assert from 'node:assert/strict';
import {
    APP_BUS_NAME, BINARY, acceptShortcut, captureArgv, createCapture, isApp, isWaylandSession, noticeForError,
    noticeForExit,
} from './capture.js';

test('argv is the binary and --capture, never a shell string', () => {
    assert.deepEqual(captureArgv(), ['ceibo-shot', '--capture']);
    assert.equal(BINARY, 'ceibo-shot');
});

test('argv honours an explicit binary path as a single element', () => {
    assert.deepEqual(captureArgv('/opt/my app/ceibo-shot'), ['/opt/my app/ceibo-shot', '--capture']);
});

test('the monitor under the pointer goes as --capture-at=X,Y,W,H', () => {
    assert.deepEqual(captureArgv(BINARY, {x: -1920, y: 0, width: 1920, height: 1080}),
        ['ceibo-shot', '--capture-at=-1920,0,1920,1080']);
});

test('without a whole monitor rectangle it is a plain --capture', () => {
    for (const monitor of [undefined, null, {}, {x: 0, y: 0}, {x: 0, y: 0, width: 0, height: 1080},
        {x: 0.5, y: 0, width: 1920, height: 1080}])
        assert.deepEqual(captureArgv(BINARY, monitor), ['ceibo-shot', '--capture']);
});

const AREA = {x: 1920, y: 0, width: 2560, height: 1440};
const NAME = '0f8e1c2a-9b3d-4e5f-a6b7-c8d9e0f1a2b3.png';
const AT = '--capture-at=1920,0,2560,1440';

test('the picture file name goes in the same argument as the monitor', () => {
    assert.deepEqual(captureArgv(BINARY, AREA, NAME), ['ceibo-shot', `${AT},${NAME}`]);
    assert.deepEqual(captureArgv(BINARY, null, NAME), ['ceibo-shot', '--capture']);
});

test('a session is Wayland unless mutter says it is not (GNOME 50 no longer says)', () => {
    assert.equal(isWaylandSession({is_wayland_compositor: () => true}), true);
    assert.equal(isWaylandSession({is_wayland_compositor: () => false}), false);
    assert.equal(isWaylandSession({}), true);
});

function harness({wayland = true, area = AREA, take = () => Promise.resolve(NAME), ok = true} = {}) {
    const seen = {taken: [], launched: [], discarded: [], logged: []};
    const state = {cancelled: false};
    const capture = createCapture({
        wayland,
        monitor: () => area,
        take: rect => {
            seen.taken.push(rect);
            return take(rect);
        },
        launch: argv => {
            seen.launched.push(argv);
            return Promise.resolve(ok);
        },
        discard: name => seen.discarded.push(name),
        log: e => seen.logged.push(e.message),
    });
    return {
        seen,
        state,
        run: () => capture.launch(() => state.cancelled),
        answer: () => capture.answer(() => state.cancelled),
    };
}

const settled = () => new Promise(resolve => setImmediate(resolve));

test('on Wayland the picture of the monitor is taken and handed to the app', async () => {
    const {seen, run} = harness();
    await run();
    await settled();
    assert.deepEqual(seen.taken, [AREA]);
    assert.deepEqual(seen.launched, [['ceibo-shot', `${AT},${NAME}`]]);
    assert.deepEqual(seen.discarded, []);
});

test('on X11, or without a monitor rectangle, no picture is taken', async () => {
    const x11 = harness({wayland: false});
    await x11.run();
    assert.deepEqual(x11.seen.taken, []);
    assert.deepEqual(x11.seen.launched, [['ceibo-shot', AT]]);
    const unknown = harness({area: null});
    await unknown.run();
    assert.deepEqual(unknown.seen.taken, []);
    assert.deepEqual(unknown.seen.launched, [['ceibo-shot', '--capture']]);
});

test('a picture that cannot be taken falls back to the launch without a file', async () => {
    const {seen, run} = harness({
        take: () => Promise.reject(new Error('no space')),
    });
    await run();
    assert.deepEqual(seen.launched, [['ceibo-shot', AT]]);
    assert.deepEqual(seen.discarded, []);
    assert.deepEqual(seen.logged, ['no space']);
});

test('the picture is deleted when the launch fails or the process exits non-zero', async () => {
    const {seen, run} = harness({ok: false});
    await run();
    await settled();
    assert.deepEqual(seen.discarded, [NAME]);
});

test('disabled while the picture was being taken: nothing is launched and it is deleted', async () => {
    let finish;
    const {seen, state, run} = harness({take: () => new Promise(resolve => (finish = resolve))});
    const running = run();
    state.cancelled = true;
    finish(NAME);
    await running;
    assert.deepEqual(seen.launched, []);
    assert.deepEqual(seen.discarded, [NAME]);
});

test('only one picture is taken at a time, and the next one works again', async () => {
    let finish;
    const {seen, run} = harness({take: () => new Promise(resolve => (finish = resolve))});
    const first = run();
    await run();
    assert.equal(seen.taken.length, 1);
    finish(NAME);
    await first;
    assert.equal(seen.launched.length, 1);
    const next = run();
    finish(NAME);
    await next;
    assert.equal(seen.taken.length, 2);
    assert.equal(seen.launched.length, 2);
});

test('the app gets the picture and the rectangle of the monitor, without a launch', async () => {
    const {seen, answer} = harness();
    assert.deepEqual(await answer(), {area: AREA, picture: NAME});
    assert.deepEqual(seen.taken, [AREA]);
    assert.deepEqual(seen.launched, []);
    assert.deepEqual(seen.discarded, []);
});

test('the app is refused without a monitor rectangle or when the picture fails', async () => {
    const unknown = harness({area: null});
    await assert.rejects(unknown.answer(), /no monitor/);
    assert.deepEqual(unknown.seen.taken, []);
    const failing = harness({take: () => Promise.reject(new Error('no space'))});
    await assert.rejects(failing.answer(), /no space/);
    // The next one is taken: the guard was released.
    await assert.rejects(failing.answer(), /no space/);
});

test('disabled while taking the picture for the app: it is deleted and refused', async () => {
    let finish;
    const {seen, state, answer} = harness({take: () => new Promise(resolve => (finish = resolve))});
    const answering = answer();
    state.cancelled = true;
    finish(NAME);
    await assert.rejects(answering, /disabled/);
    assert.deepEqual(seen.discarded, [NAME]);
});

test('the app and the shortcut share the one-picture-at-a-time guard', async () => {
    let finish;
    const {seen, run, answer} = harness({take: () => new Promise(resolve => (finish = resolve))});
    const first = run();
    await assert.rejects(answer(), /already being taken/);
    finish(NAME);
    await first;
    const second = answer();
    await run();
    assert.equal(seen.taken.length, 2);
    finish(NAME);
    await second;
    assert.equal(seen.launched.length, 1);
});

test('only the process holding the app bus name is the app', async () => {
    const pids = {':1.5': 100, ':1.6': 100, ':1.7': 200, [APP_BUS_NAME]: 100};
    const pidOf = name => name in pids ? Promise.resolve(pids[name]) : Promise.reject(new Error('no owner'));
    assert.equal(await isApp(':1.5', pidOf), true);
    assert.equal(await isApp(':1.6', pidOf), true);
    assert.equal(await isApp(':1.7', pidOf), false);
    assert.equal(await isApp(':1.8', pidOf), false);
    // Without a running app nobody is it.
    delete pids[APP_BUS_NAME];
    assert.equal(await isApp(':1.5', pidOf), false);
});

test('a missing binary tells the person to install Ceibo Shot', () => {
    const n = noticeForError({notFound: true, message: 'ignored'});
    assert.equal(n.title, 'Ceibo Shot');
    assert.equal(n.body, 'Ceibo Shot no está instalado o no está en tu PATH. Instalá Ceibo Shot para usar esta extensión.');
});

test('any other spawn error shows its message', () => {
    const n = noticeForError({notFound: false, message: 'Permission denied'});
    assert.equal(n.title, 'Ceibo Shot');
    assert.equal(n.body, 'No se pudo abrir Ceibo Shot: Permission denied');
});

test('a spawn error without a message still has a body', () => {
    assert.equal(noticeForError({notFound: false}).body, 'No se pudo abrir Ceibo Shot: error desconocido');
});

test('exit 0 shows no notice; a failing exit does', () => {
    assert.equal(noticeForExit({exited: true, status: 0}), null);
    const n = noticeForExit({exited: true, status: 2});
    assert.equal(n.title, 'Ceibo Shot');
    assert.match(n.body, /2/);
});

test('a process ended by a signal (logout, the app quitting) shows no notice', () => {
    assert.equal(noticeForExit({exited: false, status: 15}), null);
    assert.equal(noticeForExit({exited: true, status: 0}), null);
    assert.equal(noticeForExit({exited: true, status: 2}).body, 'Ceibo Shot terminó con el código 2.');
});

test('a shortcut needs a key and at least one modifier', () => {
    // Values as Gtk.accelerator_parse returns them: [ok, key, mods].
    assert.equal(acceptShortcut([true, 115, 12]), true); // <Control><Alt>s
    assert.equal(acceptShortcut([true, 115, 0]), false); // bare "s" would grab the key everywhere
    assert.equal(acceptShortcut([true, 0, 12]), false); // modifiers only
    assert.equal(acceptShortcut([true, 115, 1]), false); // <Shift>s would take the capital S
    assert.equal(acceptShortcut([true, 115, 5]), true); // <Shift><Control>s
    assert.equal(acceptShortcut([false, 0, 0]), false); // not an accelerator
});
