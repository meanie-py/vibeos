/*
 * backlog: what a client sees when a listening socket's backlog is full.
 *
 * For each listen(n), 40 non-blocking connects go to a loopback listener that does not
 * accept. Then it accepts what is queued, and one more client connects.
 */
#define FD_SETSIZE 128
#include <winsock2.h>
#include <ws2tcpip.h>
#include <stdio.h>

#define CLIENTS 40
#ifndef SOMAXCONN_HINT
#define SOMAXCONN_HINT(b) (-(b)) /* ws2def.h */
#endif

static int run(int backlog, const char *name)
{
    SOCKET l = socket(AF_INET, SOCK_STREAM, 0), c[CLIENTS], a;
    struct sockaddr_in sa = {0};
    int len = sizeof(sa), i, ok = 0, refused = 0, other = 0, last = 0, accepted = 0, r;
    DWORD first = 0, final = 0, t0;
    u_long on = 1;
    char state[CLIENTS] = {0};

    sa.sin_family = AF_INET;
    sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(l, (struct sockaddr *)&sa, sizeof(sa)) || getsockname(l, (struct sockaddr *)&sa, &len) ||
        listen(l, backlog))
    {
        printf("backlog %s: setup failed %d\n", name, WSAGetLastError());
        return 1;
    }
    t0 = GetTickCount();
    for (i = 0; i < CLIENTS; i++)
    {
        c[i] = socket(AF_INET, SOCK_STREAM, 0);
        ioctlsocket(c[i], FIONBIO, &on);
        connect(c[i], (struct sockaddr *)&sa, sizeof(sa));
    }
    while (GetTickCount() - t0 < 30000 && ok + refused + other < CLIENTS)
    {
        fd_set w, e;
        struct timeval tv = {0, 100000};
        FD_ZERO(&w);
        FD_ZERO(&e);
        for (i = 0; i < CLIENTS; i++)
            if (!state[i])
            {
                FD_SET(c[i], &w);
                FD_SET(c[i], &e);
            }
        if (select(0, NULL, &w, &e, &tv) <= 0)
            continue;
        for (i = 0; i < CLIENTS; i++)
        {
            if (state[i])
                continue;
            if (FD_ISSET(c[i], &w))
            {
                state[i] = 1;
                ok++;
            }
            else if (FD_ISSET(c[i], &e))
            {
                int err = 0, el = sizeof(err);
                getsockopt(c[i], SOL_SOCKET, SO_ERROR, (char *)&err, &el);
                state[i] = 2;
                if (err == WSAECONNREFUSED)
                    refused++;
                else
                {
                    other++;
                    last = err;
                }
                if (!first)
                    first = GetTickCount() - t0;
                final = GetTickCount() - t0;
            }
        }
    }
    printf("backlog %s: connected=%d refused=%d other=%d (err %d) pending=%d; failures from %lu to %lu ms\n",
           name, ok, refused, other, last, CLIENTS - ok - refused - other, first, final);

    ioctlsocket(l, FIONBIO, &on);
    while ((a = accept(l, NULL, NULL)) != INVALID_SOCKET)
    {
        accepted++;
        closesocket(a);
    }
    for (i = 0; i < CLIENTS; i++)
        closesocket(c[i]);
    a = socket(AF_INET, SOCK_STREAM, 0);
    r = connect(a, (struct sockaddr *)&sa, sizeof(sa));
    printf("backlog %s: accepted=%d; one more connect after draining: %s\n", name, accepted,
           r ? "failed" : "ok");
    closesocket(a);
    closesocket(l);
    fflush(stdout);
    return 0;
}

int main(void)
{
    WSADATA d;
    WSAStartup(MAKEWORD(2, 2), &d);
    run(-1, "-1");
    run(0, "0");
    run(1, "1");
    run(5, "5");
    run(16, "16");
    run(SOMAXCONN, "SOMAXCONN");
    run(SOMAXCONN_HINT(20), "SOMAXCONN_HINT(20)");
    printf("backlog: done\n");
    return 0;
}
