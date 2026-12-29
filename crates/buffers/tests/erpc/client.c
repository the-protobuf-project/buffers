/* Calls the two services of the case calls-erpc over TCP and checks what comes back. The
 * server is peer.py, which checks what it is sent. Exit status 9: nobody listens yet. */
#include "c_services_probe_calls_v1_echo_service_client.h"
#include "c_services_probe_calls_v1_math_service_client.h"
#include "erpc_client_setup.h"
#include "erpc_mbf_setup.h"
#include "erpc_transport_setup.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(what)                                                                                \
    do {                                                                                           \
        if (!(what)) {                                                                             \
            fprintf(stderr, "client.c:%d: %s\n", __LINE__, #what);                                 \
            return 1;                                                                              \
        }                                                                                          \
    } while (0)

typedef probe_calls_v1_Everything Everything;
typedef probe_calls_v1_Everything_Nested Nested;

/* What peer.py calls full(). */
static void fill(Everything *e)
{
    static Nested maybe = {(char *)"maybe", 16}, listed[2] = {{(char *)"a", 1}, {(char *)"", 0}};
    static int32_t ints[3] = {1, -2, 3};
    static char *strings[2] = {(char *)"one", (char *)""};
    static uint8_t bytes[4] = {0, 1, 2, 255};
    static binary_t blobs[1];
    static probe_calls_v1_Mode modes[2] = {probe_calls_v1_Mode_MODE_SLOW, probe_calls_v1_Mode_MODE_BROKEN};
    static probe_calls_v1_Everything_counts_entry counts[1] = {{(char *)"k", 9}};
    static probe_calls_v1_Everything_by_id_entry by_id[1];
    by_id[0].key = 5;
    by_id[0].value = maybe;
    blobs[0].data = bytes;
    blobs[0].dataLength = 4;

    memset(e, 0, sizeof *e);
    e->a_double = 1.5;
    e->a_float = -2.25f;
    e->an_int32 = -3;
    e->a_sint64 = -((int64_t)1 << 40);
    e->a_fixed32 = 4000000000u;
    e->a_bool = true;
    e->a_string = (char *)"text";
    e->some_bytes = blobs[0];
    e->mode = probe_calls_v1_Mode_MODE_BROKEN;
    e->nested = listed[0];
    e->has_maybe_int_ = true;
    e->has_maybe_string = true;
    e->maybe_string = (char *)"set";
    e->has_maybe_bytes = true;
    e->maybe_bytes = blobs[0];
    e->has_maybe_mode = true;
    e->maybe_mode = probe_calls_v1_Mode_MODE_SLOW;
    e->maybe_nested.elements = &maybe;
    e->maybe_nested.elementsCount = 1;
    e->has_maybe_nothing = true;
    e->ints.elements = ints;
    e->ints.elementsCount = 3;
    e->strings.elements = strings;
    e->strings.elementsCount = 2;
    e->blobs.elements = blobs;
    e->blobs.elementsCount = 1;
    e->modes.elements = modes;
    e->modes.elementsCount = 2;
    e->nesteds.elements = listed;
    e->nesteds.elementsCount = 2;
    memcpy(e->three_ints, ints, sizeof ints);
    memcpy(e->two_nesteds, listed, sizeof listed);
    e->counts.elements = counts;
    e->counts.elementsCount = 1;
    e->by_id.elements = by_id;
    e->by_id.elementsCount = 1;
    e->payload_case = probe_calls_v1_Everything_payload_case_item;
    e->payload.item = maybe;
    e->point.x = 7;
    e->point.has_label = true;
    e->point.label = (char *)"here";
    e->time.seconds = 1700000000;
    e->time.nanos = 5;
    e->class_ = 34;
    e->has_maybe_int = 35;
    e->last = 37;
}

static int full(void)
{
    probe_calls_v1_EchoRequest req;
    probe_calls_v1_EchoResponse resp;
    Everything *e = &resp.everything;
    fill(&req.everything);
    memset(&resp, 0, sizeof resp);
    CHECK(probe_calls_v1_EchoService_Echo(&req, &resp) == 42);
    CHECK(e->a_double == 1.5 && e->a_sint64 == req.everything.a_sint64 && e->a_fixed32 == 4000000000u);
    CHECK(strcmp(e->a_string, "text") == 0 && strcmp(e->maybe_string, "set") == 0);
    CHECK(e->some_bytes.dataLength == 4 && memcmp(e->some_bytes.data, "\0\1\2\377", 4) == 0);
    CHECK(e->mode == probe_calls_v1_Mode_MODE_BROKEN && e->has_maybe_mode && e->has_maybe_int_);
    CHECK(e->maybe_nested.elementsCount == 1 && strcmp(e->maybe_nested.elements[0].name, "maybe") == 0);
    CHECK(e->nesteds.elementsCount == 2 && e->three_ints[1] == -2 && e->two_nesteds[0].count == 1);
    CHECK(e->by_id.elements[0].key == 5 && e->by_id.elements[0].value.count == 16);
    CHECK(e->payload_case == probe_calls_v1_Everything_payload_case_item && e->payload.item.count == 16);
    CHECK(strcmp(e->point.label, "here") == 0 && e->time.seconds == 1700000000 && e->last == 37);
    return 0;
}

/* What is not set stays not set: has_ false, a list of none, NOT_SET. */
static int unset(void)
{
    probe_calls_v1_EchoRequest req;
    probe_calls_v1_EchoResponse resp;
    Everything *e = &resp.everything;
    memset(&req, 0, sizeof req);
    memset(&resp, 0, sizeof resp);
    /* A string must be there, set or not: eRPC reads it. */
    req.everything.a_string = req.everything.maybe_string = (char *)"";
    req.everything.nested.name = req.everything.point.label = (char *)"";
    req.everything.two_nesteds[0].name = req.everything.two_nesteds[1].name = (char *)"";
    CHECK(probe_calls_v1_EchoService_Echo(&req, &resp) == 42);
    CHECK(!e->has_maybe_string && !e->has_maybe_bytes && !e->point.has_label);
    CHECK(!e->has_maybe_int_ && !e->has_maybe_mode && !e->has_maybe_nothing);
    CHECK(e->maybe_nested.elementsCount == 0 && e->payload_case == 0 && e->a_string[0] == 0);
    return 0;
}

int main(int argc, char **argv)
{
    if (argc != 2)
        return 2;
    erpc_transport_t transport = erpc_transport_tcp_init("127.0.0.1", (uint16_t)atoi(argv[1]), false);
    if (transport == NULL)
        return 9;
    erpc_client_t client = erpc_client_init(transport, erpc_mbf_dynamic_init());
    initprobe_calls_v1_EchoService_client(client);
    initprobe_calls_v1_MathService_client(client);
    probe_shared_v1_Point point = {1, -2, false, (char *)""}, back;
    CHECK(full() == 0);
    CHECK(unset() == 0);
    CHECK(probe_calls_v1_EchoService_Reset() == 43);
    CHECK(probe_calls_v1_EchoService_Locate(&back) == 0 && back.x == -5 && !back.has_label);
    CHECK(probe_calls_v1_MathService_Mirror(&point, &back) == 44 && back.x == 1 && back.y == -2);
    /* peer.py expects no third message and ends, so this call gets no answer. */
    probe_calls_v1_EchoRequest more;
    probe_calls_v1_EchoResponse none;
    fill(&more.everything);
    memset(&none, 0, sizeof none);
    CHECK(probe_calls_v1_EchoService_Echo(&more, &none) == -1);
    return 0;
}
