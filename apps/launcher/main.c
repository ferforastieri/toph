#define UNICODE
#define _UNICODE
#include <windows.h>
#include <shellapi.h>
#include <shlobj.h>
#include <strsafe.h>

#define PORTAL L"https://toph.vira.ia.br/pt/conta"

// Only launch browsers from the system's installation directories.
static BOOL open_app(int folder, LPCWSTR suffix) {
    WCHAR path[MAX_PATH];
    if (FAILED(SHGetFolderPathW(NULL, folder, NULL, 0, path)) ||
        FAILED(StringCchCatW(path, MAX_PATH, suffix)) ||
        GetFileAttributesW(path) == INVALID_FILE_ATTRIBUTES) return FALSE;

    return (INT_PTR)ShellExecuteW(NULL, L"open", path, L"--app=" PORTAL,
                                  NULL, SW_SHOWNORMAL) > 32;
}

int WINAPI WinMain(HINSTANCE instance, HINSTANCE previous, LPSTR args, int show) {
    const int folders[] = {CSIDL_PROGRAM_FILESX86, CSIDL_PROGRAM_FILES};
    for (int i = 0; i < 2; ++i) {
        if (open_app(folders[i], L"\\Microsoft\\Edge\\Application\\msedge.exe") ||
            open_app(folders[i], L"\\Google\\Chrome\\Application\\chrome.exe")) return 0;
    }
    if ((INT_PTR)ShellExecuteW(NULL, L"open", PORTAL, NULL, NULL, SW_SHOWNORMAL) > 32)
        return 0;
    MessageBoxW(NULL, L"Abra " PORTAL L" no navegador.", L"Toph", MB_ICONERROR);
    return 1;
}
