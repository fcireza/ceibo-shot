import test from 'node:test';
import assert from 'node:assert/strict';
import {BINARY, acceptShortcut, captureArgv, noticeForError, noticeForExit} from './capture.js';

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
