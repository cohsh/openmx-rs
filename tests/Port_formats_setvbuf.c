/* Linux/glibc test only. Forward both calls and record the actual user buffer
 * at close. The two input streams in read_xyzfiles share one live array. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdio_ext.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static FILE *Port_stream;
static char *Port_buffer, *Port_first;
static size_t Port_size;

int setvbuf(FILE *fp, char *buf, int mode, size_t size)
{
    __typeof__(&setvbuf) Port_real = dlsym(RTLD_NEXT, "setvbuf");
    if (!Port_real || Port_stream || !buf || mode != _IOFBF) _Exit(91);
    int result = Port_real(fp, buf, mode, size);
    if (result || lseek(fileno(fp), 0, SEEK_CUR) != 0) _Exit(92);
    Port_stream = fp;
    Port_buffer = buf;
    Port_size = size;
    return result;
}

int fclose(FILE *fp)
{
    __typeof__(&fclose) Port_real = dlsym(RTLD_NEXT, "fclose");
    if (!Port_real) _Exit(93);
    if (fp == Port_stream) {
        if (fp->_IO_buf_base != Port_buffer || __flbf(fp) || __fbufsize(fp) != Port_size) _Exit(94);
        char link[64], path[PATH_MAX];
        snprintf(link, sizeof(link), "/proc/self/fd/%d", fileno(fp));
        ssize_t n = readlink(link, path, sizeof(path));
        if (n <= 0 || (size_t)n >= sizeof(path)) _Exit(95);
        path[n] = 0;
        const char *name = strrchr(path, '/');
        if (!name) _Exit(96);
        ++name;
        if (!strcmp(name, "first.xyz")) Port_first = Port_buffer;
        if (!strcmp(name, "second.xyz") && Port_first != Port_buffer) _Exit(97);
        int fd = open("Port_setvbuf.txt", O_WRONLY | O_APPEND | O_CREAT | O_NOFOLLOW, 0600);
        if (fd < 0 || dprintf(fd, "%s %zu\n", name, Port_size) < 0 || close(fd)) _Exit(98);
        Port_stream = NULL;
        Port_buffer = NULL;
    }
    return Port_real(fp);
}
