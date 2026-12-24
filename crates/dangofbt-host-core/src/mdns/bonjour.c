// Apple DNS-SD adapter. Each browser owns a separate shared connection. All
// callbacks run synchronously inside DNSServiceProcessResult on that worker.
#include <dns_sd.h>
#include <netinet/in.h>
#include <poll.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

#define MAX_IPV6 4

typedef struct {
    char name[64]; // A DNS label contains at most 63 bytes.
    uint8_t ip[4];
    uint16_t port;
    uint8_t slot;
    uint8_t ipv6[MAX_IPV6][16];
    uint32_t scope[MAX_IPV6];
    uint16_t txt_len;
    uint8_t txt[1300];
} Service;

typedef struct Session Session;

typedef struct {
    Session *owner;
    char prefix[64];
    uint8_t slot;
    bool ipv6;
} Query;

typedef struct {
    Query *query;
    uint32_t interface;
    DNSServiceRef resolve, address;
    Service service;
} Peer;

struct Session {
    DNSServiceRef connection;
    DNSServiceErrorType error;
    Query queries[2];
    Peer peers[64];
};

static void address_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                          DNSServiceErrorType error, const char *host, const struct sockaddr *addr,
                          uint32_t ttl, void *context) {
    (void)ref; (void)host; (void)ttl;
    Peer *peer = context;
    if (error || !addr) return;
    if (addr->sa_family == AF_INET) {
        const void *ip = &((const struct sockaddr_in *)addr)->sin_addr;
        if (flags & kDNSServiceFlagsAdd) memcpy(peer->service.ip, ip, 4);
        else if (!memcmp(peer->service.ip, ip, 4)) memset(peer->service.ip, 0, 4);
    } else if (addr->sa_family == AF_INET6) {
        const struct sockaddr_in6 *v6 = (const struct sockaddr_in6 *)addr;
        const uint8_t zero[16] = {0};
        const uint32_t scope = IN6_IS_ADDR_LINKLOCAL(&v6->sin6_addr) ? interface : 0;
        if (flags & kDNSServiceFlagsAdd) {
            int empty = -1, link_local = -1;
            for (int i = 0; i < MAX_IPV6; ++i) {
                if (!memcmp(peer->service.ipv6[i], &v6->sin6_addr, 16) && peer->service.scope[i] == scope)
                    return;
                if (empty < 0 && !memcmp(peer->service.ipv6[i], zero, 16)) empty = i;
                if (link_local < 0 && peer->service.scope[i] != 0) link_local = i;
            }
            int idx = empty >= 0 ? empty : (scope == 0 ? link_local : -1);
            if (idx >= 0) {
                memcpy(peer->service.ipv6[idx], &v6->sin6_addr, 16);
                peer->service.scope[idx] = scope;
            }
        } else {
            for (int i = 0; i < MAX_IPV6; ++i) {
                if (!memcmp(peer->service.ipv6[i], &v6->sin6_addr, 16) && peer->service.scope[i] == scope) {
                    memset(peer->service.ipv6[i], 0, 16);
                    peer->service.scope[i] = 0;
                    break;
                }
            }
        }
    }
}

static void resolve_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                          DNSServiceErrorType error, const char *name, const char *host,
                          uint16_t port, uint16_t length, const unsigned char *txt, void *context) {
    (void)ref; (void)flags; (void)name;
    Peer *peer = context;
    if (peer->address) DNSServiceRefDeallocate(peer->address);
    peer->address = NULL;
    memset(peer->service.ip, 0, sizeof(peer->service.ip));
    memset(peer->service.ipv6, 0, sizeof(peer->service.ipv6));
    memset(peer->service.scope, 0, sizeof(peer->service.scope));
    if (error || !port || length > sizeof(peer->service.txt)) return;
    if (length) memcpy(peer->service.txt, txt, length);
    peer->service.txt_len = length;
    peer->service.port = ntohs(port);
    DNSServiceRef query = peer->query->owner->connection;
    const uint32_t protocols = kDNSServiceProtocol_IPv4 |
        (peer->query->ipv6 ? kDNSServiceProtocol_IPv6 : 0);
    if (!DNSServiceGetAddrInfo(&query, kDNSServiceFlagsShareConnection, interface,
                               protocols, host, address_reply, peer))
        peer->address = query;
}

static void browse_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                         DNSServiceErrorType error, const char *name, const char *type,
                         const char *domain, void *context) {
    (void)ref;
    Query *browser = context;
    Session *session = browser->owner;
    if (error) {
        session->error = error;
        return;
    }
    if (strncasecmp(name, browser->prefix, strlen(browser->prefix))) return;
    Peer *empty = NULL;
    for (size_t i = 0; i < sizeof(session->peers) / sizeof(Peer); ++i) {
        Peer *peer = &session->peers[i];
        if (!peer->resolve) {
            if (!empty) empty = peer;
        } else if (peer->interface == interface && peer->query == browser &&
                   !strcasecmp(peer->service.name, name)) {
            if (!(flags & kDNSServiceFlagsAdd)) {
                if (peer->address) DNSServiceRefDeallocate(peer->address);
                DNSServiceRefDeallocate(peer->resolve);
                *peer = (Peer){0};
            }
            return;
        }
    }
    if (!empty || !(flags & kDNSServiceFlagsAdd) || strlen(name) >= sizeof(empty->service.name)) return;
    DNSServiceRef query = session->connection;
    if (DNSServiceResolve(&query, kDNSServiceFlagsShareConnection, interface, name, type, domain,
                          resolve_reply, empty)) return;
    empty->query = browser;
    empty->interface = interface;
    empty->resolve = query;
    empty->service.slot = browser->slot;
    strlcpy(empty->service.name, name, sizeof(empty->service.name));
}

static void register_reply(DNSServiceRef ref, DNSServiceFlags flags, DNSServiceErrorType error,
                           const char *name, const char *type, const char *domain, void *context) {
    (void)ref; (void)flags; (void)name; (void)type; (void)domain;
    if (error) ((Session *)context)->error = error;
}

void dango_bonjour_close(Session *session) {
    // Deallocating the parent cancels all its outstanding child operations.
    if (session->connection) DNSServiceRefDeallocate(session->connection);
    free(session);
}

int32_t dango_bonjour_open(Session **out) {
    Session *session = calloc(1, sizeof(Session));
    if (!session) return kDNSServiceErr_NoMemory;
    DNSServiceErrorType error = DNSServiceCreateConnection(&session->connection);
    if (error) free(session);
    else *out = session;
    return error;
}

int32_t dango_bonjour_add(Session *session, uint32_t interface, const char *type,
                          const char *name, uint16_t port, const uint8_t *txt, uint16_t length,
                          const char *prefix, uint8_t slot, bool ipv6) {
    if (slot >= sizeof(session->queries) / sizeof(Query)) return kDNSServiceErr_BadParam;
    Query *query = &session->queries[slot];
    if (query->owner) return kDNSServiceErr_BadParam;
    query->owner = session;
    query->slot = slot;
    query->ipv6 = ipv6;
    if (name && port) {
        DNSServiceRef registration = session->connection;
        DNSServiceErrorType error = DNSServiceRegister(&registration, kDNSServiceFlagsShareConnection,
            interface, name, type, "local.", NULL, htons(port), length, length ? txt : NULL, register_reply, session);
        if (error) return error;
    }
    if (!prefix) return kDNSServiceErr_NoError;
    strlcpy(query->prefix, prefix, sizeof(query->prefix));
    DNSServiceRef browse = session->connection;
    return DNSServiceBrowse(&browse, kDNSServiceFlagsShareConnection, interface, type,
                            "local.", browse_reply, query);
}

// Return a complete snapshot, or a negative DNSServiceErrorType. Never wait on
// an empty socket and limit each turn so HTTP requests keep making progress.
int32_t dango_bonjour_poll(Session *session, Service *out, size_t capacity) {
    struct pollfd fd = {.fd = DNSServiceRefSockFD(session->connection), .events = POLLIN};
    for (unsigned i = 0; i < 32 && poll(&fd, 1, 0) > 0; ++i) {
        if (!(fd.revents & POLLIN)) return kDNSServiceErr_ServiceNotRunning;
        DNSServiceErrorType error = DNSServiceProcessResult(session->connection);
        if (error) return error;
        if (session->error) return session->error;
    }
    size_t count = 0;
    static const uint8_t zero_v6[MAX_IPV6][16] = {0};
    for (size_t i = 0; i < sizeof(session->peers) / sizeof(Peer) && count < capacity; ++i) {
        const Service *service = &session->peers[i].service;
        if (service->ip[0] || memcmp(service->ipv6, zero_v6, sizeof(zero_v6)))
            out[count++] = *service;
    }
    return (int32_t)count;
}
