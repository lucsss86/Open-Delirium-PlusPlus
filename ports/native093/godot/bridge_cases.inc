 case CORE_VERSION:oi(ret,nm_core_version());return;
 case NUMBER_SCHEMA:oi(ret,nm_number_schema());return;
 case NETWORK_ENABLE:if(a)res=nm_agent_network_enable(a,k);break;
 case NETWORK_LOCK:if(a)res=nm_agent_network_lock(a,k);break;
 case NETWORK_HAZARD:{float f[14];int n=input_array(args[2],f,14);if(a&&(n==0||n==14))res=nm_agent_network_hazard(a,k,n?f:N,n);break;}
 case NETWORK_STATUS:{float f[12];int n=a?nm_agent_network_status(a,f,12):0;oa(ret,f,n>0?n:0);return;}
 case NETWORK_SHIELD_POSE:{float f[147];int n=input_array(args[1],f,147);if(a&&(n==0||n==147))res=nm_agent_network_shield_pose(a,n?f:N,n/7);break;}
