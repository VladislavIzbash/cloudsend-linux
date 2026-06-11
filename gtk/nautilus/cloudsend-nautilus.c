/* Nautilus extension adding a "Send with Cloudsend" file context-menu entry.
 *
 * Build with `make`, then symlink (or copy) the resulting
 * cloudsend-nautilus.so into a Nautilus extensions directory, e.g.
 *
 *     ~/.local/share/nautilus/extensions-4/cloudsend-nautilus.so
 *
 * or the system dir reported by
 * `pkg-config --variable=extensiondir libnautilus-extension-4`, then restart
 * Nautilus with `nautilus -q`.
 */

#define _GNU_SOURCE /* dladdr / Dl_info are glibc extensions behind this macro */

#include <dlfcn.h>
#include <limits.h>
#include <stdlib.h>

#include <gio/gio.h>
#include <glib-object.h>
#include <nautilus-extension.h>
#include <libintl.h>

typedef struct
{
    GObject parent_instance;
} CloudsendExtension;

typedef struct
{
    GObjectClass parent_class;
} CloudsendExtensionClass;

static GType cloudsend_extension_type = 0;

/* Resolves the cloudsend-gtk binary that sits in the source tree's
 * target/debug, relative to this module's real location. dladdr gives the path
 * the module was loaded from (a symlink in the extensions dir); realpath
 * resolves it back into the source tree so the relative path holds. */
static char *
cloudsend_binary_path (void)
{
    Dl_info info;
    char resolved[PATH_MAX];

    if (dladdr ((void *) cloudsend_binary_path, &info) == 0 || info.dli_fname == NULL)
        return NULL;
    if (realpath (info.dli_fname, resolved) == NULL)
        return NULL;

    /* <root>/gtk/nautilus -> <root>/target/debug/cloudsend-gtk */
    char *dir = g_path_get_dirname (resolved);
    char *bin = g_build_filename (dir, "..", "..", "target", "debug",
                                  "cloudsend-gtk", NULL);
    g_free (dir);
    return bin;
}

static void
on_activate (NautilusMenuItem *item, gpointer user_data)
{
    const char *path = g_object_get_data (G_OBJECT (item), "cloudsend-path");
    if (path == NULL)
        return;

    char *bin = cloudsend_binary_path ();
    if (bin == NULL)
        return;

    char *argv[] = { bin, "--send", (char *) path, NULL };
    g_spawn_async (NULL, argv, NULL, G_SPAWN_DEFAULT, NULL, NULL, NULL, NULL);
    g_free (bin);
}

static GList *
cloudsend_get_file_items (NautilusMenuProvider *provider, GList *files)
{
    /* Only a single local file can be sent. */
    if (files == NULL || files->next != NULL)
        return NULL;

    NautilusFileInfo *file = files->data;

    char *scheme = nautilus_file_info_get_uri_scheme (file);
    gboolean is_local = g_strcmp0 (scheme, "file") == 0;
    g_free (scheme);
    if (!is_local || nautilus_file_info_is_directory (file))
        return NULL;

    GFile *location = nautilus_file_info_get_location (file);
    char *path = location != NULL ? g_file_get_path (location) : NULL;
    g_clear_object (&location);
    if (path == NULL)
        return NULL;

    NautilusMenuItem *item = nautilus_menu_item_new (
        "CloudsendExtension::send",
        gettext("Send with Cloudsend"),
        gettext("Send this file with Cloudsend"),
        NULL);
    /* The path is owned by the item and freed when the item is destroyed. */
    g_object_set_data_full (G_OBJECT (item), "cloudsend-path", path, g_free);
    g_signal_connect (item, "activate", G_CALLBACK (on_activate), NULL);

    return g_list_append (NULL, item);
}

static void
menu_provider_iface_init (NautilusMenuProviderInterface *iface)
{
    iface->get_file_items = cloudsend_get_file_items;
}

static void
cloudsend_extension_init (CloudsendExtension *self)
{
}

static void
cloudsend_extension_class_init (CloudsendExtensionClass *klass)
{
}

static void
cloudsend_extension_class_finalize (CloudsendExtensionClass *klass)
{
}

/* Nautilus module entry points. */

void
nautilus_module_initialize (GTypeModule *module)
{
    textdomain("cloudsend");

    static const GTypeInfo info = {
        sizeof (CloudsendExtensionClass),
        NULL,
        NULL,
        (GClassInitFunc) cloudsend_extension_class_init,
        (GClassFinalizeFunc) cloudsend_extension_class_finalize,
        NULL,
        sizeof (CloudsendExtension),
        0,
        (GInstanceInitFunc) cloudsend_extension_init,
        NULL,
    };

    cloudsend_extension_type = g_type_module_register_type (
        module, G_TYPE_OBJECT, "CloudsendExtension", &info, 0);

    static const GInterfaceInfo iface_info = {
        (GInterfaceInitFunc) menu_provider_iface_init,
        NULL,
        NULL,
    };
    g_type_module_add_interface (module, cloudsend_extension_type,
                                 NAUTILUS_TYPE_MENU_PROVIDER, &iface_info);
}

void
nautilus_module_shutdown (void)
{
}

void
nautilus_module_list_types (const GType **types, int *num_types)
{
    static GType type_list[1];

    type_list[0] = cloudsend_extension_type;
    *types = type_list;
    *num_types = 1;
}
