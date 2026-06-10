CC ?= cc
PKG := libnautilus-extension-4

CFLAGS += $(shell pkg-config --cflags $(PKG)) -fPIC -Wall -O2
LDLIBS += $(shell pkg-config --libs $(PKG)) -ldl

TARGET := libnautilus-cloudsend.so

$(TARGET): cloudsend-nautilus.c
	$(CC) $(CFLAGS) -shared -o $@ $< $(LDLIBS)

clean:
	rm -f $(TARGET)

.PHONY: clean
