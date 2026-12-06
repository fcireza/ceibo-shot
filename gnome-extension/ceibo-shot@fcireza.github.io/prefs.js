import Adw from 'gi://Adw';
import Gtk from 'gi://Gtk';

import {acceptShortcut} from './capture.js';
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

const KEY = 'capture-shortcut';

export default class CeiboShotPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();
        const page = new Adw.PreferencesPage();
        const group = new Adw.PreferencesGroup({
            title: 'Atajo de captura',
            description: 'Combinación con al menos un modificador además de Shift, por ejemplo <Control><Alt>s. Dejalo vacío para desactivar el atajo.',
        });
        const row = new Adw.EntryRow({title: 'Atajo', show_apply_button: true});
        row.set_text(settings.get_strv(KEY)[0] ?? '');
        row.connect('apply', () => {
            const text = row.get_text().trim();
            if (text === '') {
                settings.set_strv(KEY, []);
                row.remove_css_class('error');
                return;
            }
            const parsed = Gtk.accelerator_parse(text);
            if (acceptShortcut(parsed)) {
                // Store GTK's canonical form, which Mutter parses reliably.
                const name = Gtk.accelerator_name(parsed[1], parsed[2]);
                settings.set_strv(KEY, [name]);
                row.set_text(name);
                row.remove_css_class('error');
            } else {
                row.add_css_class('error');
            }
        });
        group.add(row);
        page.add(group);
        window.add(page);
        window._settings = settings; // keep alive for the window's lifetime
    }
}
