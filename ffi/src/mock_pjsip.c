#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t pj_status_t;
typedef int32_t pj_bool_t;

#define PJ_SUCCESS 0
#define PJ_TRUE 1
#define PJ_FALSE 0

typedef struct {
    char *ptr;
    int32_t slen;
} pj_str_t;

typedef struct {
    char _unused;
} pj_pool_t;

typedef struct {
    char _unused;
} pj_pool_factory;

typedef struct {
    char _unused;
} pjsip_endpoint;

typedef struct {
    char _unused;
} pjsip_tpfactory;

typedef struct {
    pj_str_t host;
    uint16_t port;
} pjsip_host_port;

typedef struct {
    char _unused;
} pjsip_transport;

typedef struct {
    char _unused;
} pjsip_dialog;

typedef struct {
    char _unused;
} pjsip_inv_session;

typedef struct {
    char _unused;
} pjsip_tx_data;

typedef struct {
    char _unused;
} pjsip_user_agent;

typedef struct {
    char _unused;
} pjmedia_endpt;

typedef struct {
    char _unused;
} pjmedia_transport;

typedef struct {
    char _unused;
} pjmedia_sdp_session;

typedef struct {
    char _unused;
} pjmedia_srtp_setting;

typedef struct {
    char name[64];
    int32_t input_count;
    int32_t output_count;
    int32_t default_samples_per_sec;
    char driver[32];
    int32_t caps;
    int32_t routes;
} pjmedia_aud_dev_info;

typedef struct {
    int32_t dir;
    int32_t rec_id;
    int32_t play_id;
    int32_t clock_rate;
    int32_t channel_count;
    int32_t samples_per_frame;
    int32_t bits_per_sample;
    int32_t flags;
    int32_t format;
    int32_t input_latency_ms;
    int32_t output_latency_ms;
} pjmedia_aud_param;

typedef struct {
    char _unused;
} pjmedia_aud_stream;

typedef struct {
    int32_t sec;
    int32_t msec;
} pj_time_val;

static void *mock_alloc(size_t size) {
    void *p = malloc(size > 0 ? size : 1);
    return p;
}

pj_status_t pj_init(void) { return PJ_SUCCESS; }
pj_status_t pj_shutdown(void) { return PJ_SUCCESS; }

pj_pool_t *pj_create_memory_pool(pj_pool_factory *pf,
                                 const char *name,
                                 uint32_t initial_size,
                                 uint32_t increment,
                                 void *callback) {
    (void)pf;
    (void)name;
    (void)initial_size;
    (void)increment;
    (void)callback;
    return (pj_pool_t *)mock_alloc(sizeof(pj_pool_t));
}

void pj_pool_release(pj_pool_t *pool) { free(pool); }

pj_status_t pjsip_endpt_create(pj_pool_factory *pf,
                               const char *name,
                               pjsip_endpoint **endpt) {
    (void)pf;
    (void)name;
    if (endpt != NULL) {
        *endpt = (pjsip_endpoint *)mock_alloc(sizeof(pjsip_endpoint));
    }
    return PJ_SUCCESS;
}

void pjsip_endpt_destroy(pjsip_endpoint *endpt) { free(endpt); }

pj_status_t pjsip_endpt_handle_events(pjsip_endpoint *endpt, pj_time_val *max_timeout) {
    (void)endpt;
    (void)max_timeout;
    return PJ_SUCCESS;
}

const char *pj_get_version_ffi(void) { return "mock-pjproject/0.1"; }

pj_status_t pjsip_tls_transport_start(pjsip_endpoint *endpt,
                                      void *opt,
                                      const pjsip_host_port *local,
                                      const pjsip_host_port *a_name,
                                      int32_t async_cnt,
                                      pjsip_tpfactory **p_factory) {
    (void)endpt;
    (void)opt;
    (void)local;
    (void)a_name;
    (void)async_cnt;
    if (p_factory != NULL) {
        *p_factory = (pjsip_tpfactory *)mock_alloc(sizeof(pjsip_tpfactory));
    }
    return PJ_SUCCESS;
}

pj_status_t pjsip_udp_transport_start(pjsip_endpoint *endpt,
                                      const pjsip_host_port *local,
                                      const pjsip_host_port *a_name,
                                      int32_t async_cnt,
                                      pjsip_transport **p_transport) {
    (void)endpt;
    (void)local;
    (void)a_name;
    (void)async_cnt;
    if (p_transport != NULL) {
        *p_transport = (pjsip_transport *)mock_alloc(sizeof(pjsip_transport));
    }
    return PJ_SUCCESS;
}

pj_status_t pjsip_inv_create_uac(pjsip_dialog *dlg,
                                 pjmedia_sdp_session *local_sdp,
                                 int32_t options,
                                 pjsip_inv_session **p_inv) {
    (void)dlg;
    (void)local_sdp;
    (void)options;
    if (p_inv != NULL) {
        *p_inv = (pjsip_inv_session *)mock_alloc(sizeof(pjsip_inv_session));
    }
    return PJ_SUCCESS;
}

pj_status_t pjsip_inv_send_msg(pjsip_inv_session *inv, pjsip_tx_data *tdata) {
    (void)inv;
    free(tdata);
    return PJ_SUCCESS;
}

pj_status_t pjsip_inv_terminate(pjsip_inv_session *inv, int32_t st_code) {
    (void)st_code;
    free(inv);
    return PJ_SUCCESS;
}

int32_t pjmedia_aud_dev_count(void) { return 2; }

pj_status_t pjmedia_aud_dev_get_info(int32_t id, pjmedia_aud_dev_info *info) {
    if (info == NULL) {
        return -1;
    }
    memset(info, 0, sizeof(*info));
    snprintf(info->name, sizeof(info->name), "Mock Audio Device %d", id);
    snprintf(info->driver, sizeof(info->driver), "mock");
    info->input_count = 1;
    info->output_count = 1;
    info->default_samples_per_sec = 8000;
    info->caps = 0;
    info->routes = 0;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_dev_default_param(int32_t id, pjmedia_aud_param *param) {
    (void)id;
    if (param == NULL) {
        return -1;
    }
    memset(param, 0, sizeof(*param));
    param->clock_rate = 8000;
    param->channel_count = 1;
    param->bits_per_sample = 16;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_stream_create(const pjmedia_aud_param *param,
                                      void *rec_cb,
                                      void *play_cb,
                                      void *user_data,
                                      pjmedia_aud_stream **p_strm) {
    (void)param;
    (void)rec_cb;
    (void)play_cb;
    (void)user_data;
    if (p_strm != NULL) {
        *p_strm = (pjmedia_aud_stream *)mock_alloc(sizeof(pjmedia_aud_stream));
    }
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_stream_start(pjmedia_aud_stream *strm) {
    (void)strm;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_stream_stop(pjmedia_aud_stream *strm) {
    (void)strm;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_stream_destroy(pjmedia_aud_stream *strm) {
    free(strm);
    return PJ_SUCCESS;
}

pj_status_t pjmedia_aud_stream_set_cap(pjmedia_aud_stream *strm,
                                       int32_t cap,
                                       const void *value) {
    (void)strm;
    (void)cap;
    (void)value;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_sdp_parse(pj_pool_t *pool,
                              char *buf,
                              int32_t len,
                              pjmedia_sdp_session **p_sdp) {
    (void)pool;
    (void)buf;
    (void)len;
    if (p_sdp != NULL) {
        *p_sdp = (pjmedia_sdp_session *)mock_alloc(sizeof(pjmedia_sdp_session));
    }
    return PJ_SUCCESS;
}

pj_status_t pjmedia_transport_udp_create(pjmedia_endpt *endpt,
                                         const char *name,
                                         int32_t port,
                                         int32_t options,
                                         pjmedia_transport **p_tp) {
    (void)endpt;
    (void)name;
    (void)port;
    (void)options;
    if (p_tp != NULL) {
        *p_tp = (pjmedia_transport *)mock_alloc(sizeof(pjmedia_transport));
    }
    return PJ_SUCCESS;
}

pj_status_t pjmedia_transport_srtp_create(pjmedia_endpt *endpt,
                                          pjmedia_transport *tp,
                                          const pjmedia_srtp_setting *opt,
                                          pjmedia_transport **p_tp) {
    (void)endpt;
    (void)opt;
    if (p_tp != NULL) {
        *p_tp = tp;
    }
    return PJ_SUCCESS;
}

pj_status_t pjmedia_transport_media_start(pjmedia_transport *tp,
                                          pj_pool_t *pool,
                                          const pjmedia_sdp_session *local_sdp,
                                          const pjmedia_sdp_session *remote_sdp,
                                          int32_t media_idx) {
    (void)tp;
    (void)pool;
    (void)local_sdp;
    (void)remote_sdp;
    (void)media_idx;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_transport_media_stop(pjmedia_transport *tp) {
    (void)tp;
    return PJ_SUCCESS;
}

pj_status_t pjmedia_transport_close(pjmedia_transport *tp) {
    free(tp);
    return PJ_SUCCESS;
}

pj_status_t pjmedia_endpt_create(pj_pool_factory *pf,
                                 void *ioqueue,
                                 int32_t worker_cnt,
                                 pjmedia_endpt **p_endpt) {
    (void)pf;
    (void)ioqueue;
    (void)worker_cnt;
    if (p_endpt != NULL) {
        *p_endpt = (pjmedia_endpt *)mock_alloc(sizeof(pjmedia_endpt));
    }
    return PJ_SUCCESS;
}

pj_status_t pjmedia_endpt_destroy(pjmedia_endpt *endpt) {
    free(endpt);
    return PJ_SUCCESS;
}

pj_status_t pjsip_dlg_create_uac(pjsip_user_agent *ua,
                                 const pj_str_t *local_uri,
                                 const pj_str_t *local_contact,
                                 const pj_str_t *remote_uri,
                                 const pj_str_t *target,
                                 pjsip_dialog **p_dlg) {
    (void)ua;
    (void)local_uri;
    (void)local_contact;
    (void)remote_uri;
    (void)target;
    if (p_dlg != NULL) {
        *p_dlg = (pjsip_dialog *)mock_alloc(sizeof(pjsip_dialog));
    }
    return PJ_SUCCESS;
}

pj_status_t pjsip_inv_invite(pjsip_inv_session *inv, pjsip_tx_data **p_tdata) {
    (void)inv;
    if (p_tdata != NULL) {
        *p_tdata = (pjsip_tx_data *)mock_alloc(sizeof(pjsip_tx_data));
    }
    return PJ_SUCCESS;
}

pj_status_t pjsip_inv_end_session(pjsip_inv_session *inv,
                                  int32_t st_code,
                                  const pj_str_t *st_text,
                                  pjsip_tx_data **p_tdata) {
    (void)inv;
    (void)st_code;
    (void)st_text;
    if (p_tdata != NULL) {
        *p_tdata = (pjsip_tx_data *)mock_alloc(sizeof(pjsip_tx_data));
    }
    return PJ_SUCCESS;
}
