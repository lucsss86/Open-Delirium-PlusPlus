// Test-only data adapters for compiling the user-supplied ORIGINAL
// ArmPlacementImpl.cpp unchanged (apart from its SDK include directives).
// This is not a second implementation of the ArmPlacement algorithm.
#include <cmath>
#include <algorithm>
#define NM_BEHAVIOUR_LIB_NAMESPACE Original
#define NMP_UNUSED(x) x
#define MR_OUTPUT_DEBUG_ARG(x) x
#define SCALE_DIST(x) (x)
#define SCALE_TIME(x) (x)
#define MR_DEBUG_DRAW_VECTOR(...)
#define MR_DEBUG_DRAW_POINT(...)
#define MR_DEBUG_DRAW_MATRIX(...)
namespace MR { struct InstanceDebugInterface {}; }
namespace NMP {
struct Vector3 {
  float x=0,y=0,z=0;enum InitType {InitTypeZero};
  Vector3()=default;Vector3(InitType){} Vector3(float a,float b,float c):x(a),y(b),z(c){}
  Vector3 operator+(Vector3 b)const{return{x+b.x,y+b.y,z+b.z};}
  Vector3 operator-(Vector3 b)const{return{x-b.x,y-b.y,z-b.z};}
  Vector3 operator-()const{return{-x,-y,-z};}
  Vector3 operator*(float s)const{return{x*s,y*s,z*s};}
  Vector3 operator/(float s)const{return{x/s,y/s,z/s};}
  Vector3& operator+=(Vector3 b){*this=*this+b;return *this;}
  Vector3& operator-=(Vector3 b){*this=*this-b;return *this;}
  float dot(Vector3 b)const{return (x*b.x+y*b.y)+z*b.z;}
  float magnitudeSquared()const{return dot(*this);}
  float magnitude()const{return std::sqrt(magnitudeSquared());}
  float normaliseGetLength(){float n=magnitude();if(n>0)*this=*this/n;return n;}
  void fastNormalise(){normaliseGetLength();}
  void clampMagnitude(float max){float n=magnitude();if(n>max&&n>0)*this=*this*(max/n);}
  Vector3 getComponentOrthogonalToDir(Vector3 n)const{return *this-n*dot(n);}
};
inline Vector3 operator*(float s,Vector3 v){return v*s;}
inline Vector3 vNormalise(Vector3 v){v.normaliseGetLength();return v;}
inline float vDot(Vector3 a,Vector3 b){return a.dot(b);}
template<class T>T maximum(T a,T b){return std::max(a,b);}
template<class T>T minimum(T a,T b){return std::min(a,b);}
template<class T>T clampValue(T a,T b,T c){return std::clamp(a,b,c);}
inline float nmfabs(float x){return std::fabs(x);}
inline float sqr(float x){return x*x;}
template<class T>void smoothExponential(T&val,float dt,const T&to,float time){float lambda=dt/time;val=to+(val-to)/(1.0f+lambda+0.5f*lambda*lambda);}
}
namespace ER {
enum {placementControl=1,avoidControl=2};
struct LimbTransform {
  NMP::Vector3 p,front,up,right,normal;
  NMP::Vector3 translation()const{return p;}
  NMP::Vector3 frontDirection()const{return front;}
  NMP::Vector3 upDirection()const{return up;}
  NMP::Vector3 rightDirection()const{return right;}
  NMP::Vector3 normalDirection()const{return normal;}
};
using HandFootTransform=LimbTransform;
}
namespace Original {
using NMP::Vector3;
struct LimbHandleData {Vector3 velocity;};
struct SpatialTarget {Vector3 position,normal,velocity;};
struct Scaling {float scaleTime(float x){return x;}float scaleDist(float x){return x;}};
struct Shared {ER::LimbTransform m_endTM,m_rootTM;Vector3 m_basePosition;LimbHandleData m_endData;struct{ER::LimbTransform m_transform;}m_reachLimit;bool m_isConstrained=false;};
struct RootData {Shared armLimbSharedStates[2],headLimbSharedStates[1];};
struct Root {RootData* data;};
struct OwnerData {int childIndex=0;float length=1,normalDriveCompensation=1,normalStiffness=12,normalDampingRatio=1;Scaling dimensionalScaling;};
struct OwnerInputs {Vector3 shoulders;Vector3 getCentreOfShoulders()const{return shoulders;}};
struct Owner {Root*owner;OwnerData*data;OwnerInputs*in;};
struct Inputs {
  SpatialTarget target;float importance=0,maxExtension=1;
  const SpatialTarget&getTarget()const{return target;}
  float getTargetImportance()const{return importance;}
  float getMaxArmExtensionScaleImportance()const{return 1;}
  float getMaxArmExtensionScale()const{return maxExtension;}
  float getSwivelAmountImportance()const{return 0;}
  float getSwivelAmount()const{return 0;}
};
struct Data {bool isInRange=false;};
struct LimbControl {
  Vector3 position,normal,velocity;float normalWeight=0,gravity=0,drive=0;
  void reinit(float,float,float d){drive=d;}
  void setGravityCompensation(float x){gravity=x;}
  void setTargetPos(Vector3 p,float,Vector3 v){position=p;velocity=v;}
  void setTargetPos(Vector3 p,float){position=p;}
  void setRootSupportedAmount(float){}
  void setTargetNormal(Vector3 n,float w){normal=n;normalWeight=w;}
  void setEndSupportAmount(float){}void setImplicitStiffness(float){}
  void setControlAmount(int,float){}void setSwivelAmount(float){}
};
struct Outputs {
  LimbControl control;float importance=0,wrist=0;
  LimbControl&startControlModification(){return control;}
  void setWristLimitReduction(float w){wrist=w;}
  void stopControlModification(float x){importance=x;}
};
struct ArmPlacementUpdatePackage {Owner*owner;Inputs*in;Data*data;Outputs*out;void update(float,MR::InstanceDebugInterface*);};
struct ArmPlacement {void entry();};
struct HeadInputs {
  SpatialTarget target;float importance=0,radius=.5f;
  const SpatialTarget&getAvoidTarget()const{return target;}
  float getAvoidTargetImportance()const{return importance;}
  float getAvoidRadiusImportance()const{return 1;}
  float getAvoidRadius()const{return radius;}
};
struct HeadOwnerInputs{bool getUpperBodyInContact()const{return false;}};
struct HeadOwner{Root*owner;OwnerData*data;HeadOwnerInputs*in;};
struct HeadData{float importance=0,safeRadius=0;Vector3 headShift;};
struct HeadAvoidUpdatePackage{HeadOwner*owner;HeadInputs*in;HeadData*data;Outputs*out;void update(float,MR::InstanceDebugInterface*);};
}
extern "C" void original_head(const float*p,float*out){
  using namespace Original;auto v=[&](int i){return Vector3(p[i],p[i+1],p[i+2]);};
  RootData rd;Root root{&rd};OwnerData od;HeadOwnerInputs oi;HeadOwner owner{&root,&od,&oi};HeadInputs in;HeadData data;Outputs output;
  rd.headLimbSharedStates[0].m_endTM.p=v(0);in.target.position=v(3);in.target.normal=v(6);in.importance=p[9];in.radius=p[10];data.importance=p[12];
  HeadAvoidUpdatePackage pkg{&owner,&in,&data,&output};pkg.update(p[11],nullptr);
  out[0]=data.headShift.x;out[1]=data.headShift.y;out[2]=data.headShift.z;out[3]=output.importance;
}
extern "C" void original_placement(const float*p,float*out){
  using namespace Original;auto v=[&](int i){return Vector3(p[i],p[i+1],p[i+2]);};
  RootData rd;Root root{&rd};OwnerData od;OwnerInputs oi;Owner owner{&root,&od,&oi};Inputs in;Data data;Outputs output;
  auto&s=rd.armLimbSharedStates[0];in.target={v(0),v(3),v(6)};in.importance=p[38];in.maxExtension=p[37];
  s.m_basePosition=v(9);oi.shoulders=v(12);s.m_rootTM.front=v(15);s.m_rootTM.up=v(18);s.m_rootTM.right=v(21);
  s.m_endTM.p=v(24);s.m_endData.velocity=v(27);s.m_endTM.normal=v(30);s.m_reachLimit.m_transform.p=v(33);
  od.length=p[36];od.normalDriveCompensation=p[41];s.m_isConstrained=p[39]!=0;data.isInRange=p[40]!=0;
  ArmPlacementUpdatePackage pkg{&owner,&in,&data,&output};pkg.update(1.0f/60.0f,nullptr);
  const auto&c=output.control;float r[]={c.position.x,c.position.y,c.position.z,c.normal.x,c.normal.y,c.normal.z,c.velocity.x,c.velocity.y,c.velocity.z,output.importance,c.normalWeight,output.wrist,c.gravity,c.drive,float(data.isInRange)};
  std::copy(r,r+15,out);
}
