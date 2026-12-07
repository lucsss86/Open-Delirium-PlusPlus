#include "open_delirium_behaviours.h"
#include <math.h>

/* Fred integration example. Call start once, update before each physics tick.
 * The caller initializes the SDK/body and starts balance through existing APIs. */
int start_psanimate(NmAgent *agent) {
    if (nm_agent_psanimate_joint_count(agent) != 20) return NM_E_ARG;
    float weights[20] = {0};
    for (int i=0;i<20;i++) {
        int part=nm_agent_psanimate_joint_part(agent,i);
        if (part==14 || part==18) weights[i]=0.8f;
    }
    int r=nm_agent_psanimate_configure(agent,NM_PS_ADAPTIVE,0,0);
    return r<0 ? r : nm_agent_psanimate_weights(agent,weights,20);
}
int update_psanimate(NmAgent *agent,float phase) {
    float angles[60]={0};
    for(int i=0;i<20;i++) {
        int part=nm_agent_psanimate_joint_part(agent,i);
        if(part==14 || part==18) angles[i*3]=0.3f*sinf(phase);
    }
    return nm_agent_psanimate_angles(agent,angles,20,1);
}
