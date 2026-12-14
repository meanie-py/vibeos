# Admission wraps actual native tools, and ONE coordinator: a cargo cell edge
# (VIBEOS_EDGE_LAUNCHER, used by add_cargo_module in gcc.cmake). Its cargo runs one step at a
# time, and every brokered tool under it passes through on the edge's grant
# (VIBEOS_HOST_JOB_HELD), so the edge never waits on a ticket of its own child. That is what
# keeps a full broker deadlock-free (host-jobs processes.rs
# edges_saturating_every_slot_finish_with_children_on_their_grant). Before it, ~80% of an
# edge's CPU (cargo's fresh checks, build scripts) ran outside admission: a no-op amd64
# build spent 203 CPU-s unbrokered (2026-12-12). Never wrap ninja or a parallel cargo this
# way: their children would share one slot. Keep the existing compile cache inside
# admission so a cache hit immediately yields its slot.
set(VIBEOS_EDGE_LAUNCHER "")
if(CMAKE_HOST_SYSTEM_NAME STREQUAL "Linux")
    set(_host_jobs "${REACTOS_SOURCE_DIR}/.cache/host-jobs/host-jobs")
    set(VIBEOS_EDGE_LAUNCHER "${_host_jobs}" --kind edge --)
    get_property(_compile_launcher GLOBAL PROPERTY RULE_LAUNCH_COMPILE)
    set_property(GLOBAL PROPERTY RULE_LAUNCH_COMPILE
        "\"${_host_jobs}\" --kind compile -- ${_compile_launcher}")
    set_property(GLOBAL PROPERTY RULE_LAUNCH_LINK
        "\"${_host_jobs}\" --kind link --")
endif()
