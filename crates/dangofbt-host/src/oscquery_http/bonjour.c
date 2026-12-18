// Apple DNS-SD adapter. The OSCQuery worker owns one shared connection. All
// callbacks run synchronously inside DNSServiceProcessResult on that worker.
#include <dns_sd.h>
#include <netinet/in.h>
#include <poll.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

typedef struct {
    char name[64]; // A DNS label contains at most 63 bytes.
    uint8_t ip[4];
    uint16_t port;
    uint8_t http;
} Service;

typedef struct Session Session;

typedef struct {
    Session *owner;
    uint32_t interface;
    DNSServiceRef resolve, address;
    Service service;
} Peer;

struct Session {
    DNSServiceRef connection;
    DNSServiceErrorType error;
    Peer peers[64];
};

static void address_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                          DNSServiceErrorType error, const char *host, const struct sockaddr *addr,
                          uint32_t ttl, void *context) {
    (void)ref; (void)interface; (void)host; (void)ttl;
    Peer *peer = context;
    if (error || !addr || addr->sa_family != AF_INET) return;
    const struct in_addr *ip = &((const struct sockaddr_in *)addr)->sin_addr;
    if (flags & kDNSServiceFlagsAdd)
        memcpy(peer->service.ip, ip, 4);
    else if (!memcmp(peer->service.ip, ip, 4))
        memset(peer->service.ip, 0, 4);
}

static void resolve_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                          DNSServiceErrorType error, const char *name, const char *host,
                          uint16_t port, uint16_t length, const unsigned char *txt, void *context) {
    (void)ref; (void)flags; (void)name; (void)length; (void)txt;
    Peer *peer = context;
    if (peer->address) DNSServiceRefDeallocate(peer->address);
    peer->address = NULL;
    memset(peer->service.ip, 0, 4);
    if (error || !port) return;
    peer->service.port = ntohs(port);
    DNSServiceRef query = peer->owner->connection;
    if (!DNSServiceGetAddrInfo(&query, kDNSServiceFlagsShareConnection, interface,
                               kDNSServiceProtocol_IPv4, host, address_reply, peer))
        peer->address = query;
}

static void browse_reply(DNSServiceRef ref, DNSServiceFlags flags, uint32_t interface,
                         DNSServiceErrorType error, const char *name, const char *type,
                         const char *domain, void *context) {
    (void)ref;
    Session *session = context;
    if (error) {
        session->error = error;
        return;
    }
    // Only resolve VRChat clients. Retain separate results for Ethernet and Wi-Fi.
    if (strncasecmp(name, "VRChat-Client", sizeof("VRChat-Client") - 1)) return;
    const bool http = !strncasecmp(type, "_oscjson.", sizeof("_oscjson.") - 1);
    Peer *empty = NULL;
    for (size_t i = 0; i < sizeof(session->peers) / sizeof(Peer); ++i) {
        Peer *peer = &session->peers[i];
        if (!peer->resolve) {
            if (!empty) empty = peer;
        } else if (peer->interface == interface && peer->service.http == http &&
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
    empty->owner = session;
    empty->interface = interface;
    empty->resolve = query;
    empty->service.http = http;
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

int32_t dango_bonjour_open(Session **out, const char *name, uint16_t http_port,
                           uint16_t osc_port, bool discover, uint32_t interface) {
    Session *session = calloc(1, sizeof(Session));
    if (!session) return kDNSServiceErr_NoMemory;
    DNSServiceErrorType error = DNSServiceCreateConnection(&session->connection);
    if (error) {
        free(session);
        return error;
    }
    const char *types[] = {"_oscjson._tcp", "_osc._udp"};
    const uint16_t ports[] = {http_port, osc_port};
    const char txt[] = "\x09txtvers=1";
    for (size_t i = 0; i < 2 && !error; ++i) {
        DNSServiceRef registration = session->connection;
        error = DNSServiceRegister(&registration, kDNSServiceFlagsShareConnection, interface,
                                   name, types[i], "local.", NULL, htons(ports[i]),
                                   sizeof(txt) - 1, txt, register_reply, session);
        if (!error && discover) {
            DNSServiceRef browse = session->connection;
            error = DNSServiceBrowse(&browse, kDNSServiceFlagsShareConnection, interface,
                                     types[i], "local.", browse_reply, session);
        }
    }
    if (error) dango_bonjour_close(session);
    else *out = session;
    return error;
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
    for (size_t i = 0; i < sizeof(session->peers) / sizeof(Peer) && count < capacity; ++i) {
        const Service *service = &session->peers[i].service;
        if (service->ip[0]) out[count++] = *service;
    }
    return (int32_t)count;
}
