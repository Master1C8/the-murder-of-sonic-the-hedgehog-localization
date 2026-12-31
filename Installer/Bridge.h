#pragma once
#include <stdbool.h>
#include <stddef.h>
// Commands and HTML are borrowed until return. The caller frees each UTF-8
// snapshot with sonic_free and waits for the busy flag to clear before exit.
void sonic_command(const char * _Nonnull command);
char * _Nonnull sonic_text(int field, size_t index);
void sonic_free(char * _Nonnull text);
bool sonic_newer(const char * _Nonnull html);
void sonic_defaults(const char * _Nonnull name, const char * _Nonnull languages);
