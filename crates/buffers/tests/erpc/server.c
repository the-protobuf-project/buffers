/* Serves the two services of the case calls-erpc over TCP: every answer is what came
 * in, moved and not copied, so what the other side gets back went through C both ways. */
#include "c_services_probe_calls_v1_echo_service_server.h"
#include "c_services_probe_calls_v1_math_service_server.h"
#include "erpc_mbf_setup.h"
#include "erpc_port.h"
#include "erpc_server_setup.h"
#include "erpc_transport_setup.h"
#include <stdlib.h>
#include <string.h>

/* eRPC frees both messages after the call, so the request is left with nothing. */
#define MOVE(to, from)                                                                             \
    do {                                                                                           \
        memcpy((to), (from), sizeof *(to));                                                        \
        memset((void *)(from), 0, sizeof *(from));                                                 \
    } while (0)

int32_t probe_calls_v1_EchoService_Echo(const probe_calls_v1_EchoRequest *req, probe_calls_v1_EchoResponse *resp)
{
    MOVE(&resp->everything, &req->everything);
    return 42;
}

int32_t probe_calls_v1_EchoService_Reset(void)
{
    return 43;
}

int32_t probe_calls_v1_EchoService_Locate(probe_shared_v1_Point *resp)
{
    /* No label. eRPC reads a string whether it is set or not, and frees it. */
    memset(resp, 0, sizeof *resp);
    resp->label = (char *)erpc_malloc(1);
    resp->label[0] = 0;
    resp->x = -5;
    resp->y = 6;
    return 0;
}

int32_t probe_calls_v1_MathService_Mirror(const probe_shared_v1_Point *req, probe_shared_v1_Point *resp)
{
    MOVE(resp, req);
    return 44;
}

int main(int argc, char **argv)
{
    if (argc != 2)
        return 2;
    erpc_transport_t transport = erpc_transport_tcp_init("127.0.0.1", (uint16_t)atoi(argv[1]), true);
    erpc_server_t server = erpc_server_init(transport, erpc_mbf_dynamic_init());
    erpc_add_service_to_server(server, create_probe_calls_v1_EchoService_service());
    erpc_add_service_to_server(server, create_probe_calls_v1_MathService_service());
    return erpc_server_run(server) == kErpcStatus_Success ? 0 : 1;
}
