#include "open_delirium_behaviours.h"

/* The game initializes the SDK/character and starts native balance first. */
int begin_procedural_turn(NmAgent *agent) {
    return nm_agent_bodyturn_configure(agent,NM_BODYTURN_WHOLE,0,0);
}
int update_movement_facing(NmAgent *agent,float vx,float vy) {
    float desired_velocity[3]={vx,vy,0};
    return nm_agent_bodyturn_velocity(agent,desired_velocity);
}
int update_explicit_facing(NmAgent *agent,float forward_x,float forward_y) {
    float direction[3]={forward_x,forward_y,0};
    return nm_agent_bodyturn_direction(agent,direction);
}
