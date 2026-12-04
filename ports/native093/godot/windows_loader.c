/* Portable optional-plugin loading for the existing Godot C bridge. */
#ifdef _WIN32
#include <windows.h>
#include <stdio.h>
static char loader_error[128];
void *dlopen(const char *path,int flags){
    (void)flags;HMODULE h=LoadLibraryA(path);
    if(!h)snprintf(loader_error,sizeof(loader_error),"LoadLibrary failed (%lu)",(unsigned long)GetLastError());
    return (void*)h;
}
void *dlsym(void *h,const char *name){return (void*)GetProcAddress((HMODULE)h,name);}
int dlclose(void *h){return FreeLibrary((HMODULE)h)?0:-1;}
char *dlerror(void){return loader_error;}
#endif
