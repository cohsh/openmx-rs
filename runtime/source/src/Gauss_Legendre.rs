extern "C" {
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type EXX_t = EXX_Struct;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub const EPS: ::core::ffi::c_double = 1.0e-13f64;
#[no_mangle]
/// # Safety
/// The crate-level raw-source contract applies to every reached access and call.
pub unsafe extern "C" fn Gauss_Legendre(
    mut n: ::core::ffi::c_int,
    mut x: *mut ::core::ffi::c_double,
    mut w: *mut ::core::ffi::c_double,
    mut ncof: *mut ::core::ffi::c_int,
    mut flag: *mut ::core::ffi::c_int,
) {
    Gauss_Legendre2(-1.0f64, 1.0f64, x, w, n);
}
unsafe extern "C" fn Gauss_Legendre1(
    mut n: ::core::ffi::c_int,
    mut x: *mut ::core::ffi::c_double,
    mut w: *mut ::core::ffi::c_double,
    mut ncof: *mut ::core::ffi::c_int,
    mut flag: *mut ::core::ffi::c_int,
) {
    let mut pointer: [::core::ffi::c_int; 23] = [
        1 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        4 as ::core::ffi::c_int,
        6 as ::core::ffi::c_int,
        9 as ::core::ffi::c_int,
        12 as ::core::ffi::c_int,
        16 as ::core::ffi::c_int,
        20 as ::core::ffi::c_int,
        25 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        36 as ::core::ffi::c_int,
        42 as ::core::ffi::c_int,
        49 as ::core::ffi::c_int,
        56 as ::core::ffi::c_int,
        64 as ::core::ffi::c_int,
        72 as ::core::ffi::c_int,
        82 as ::core::ffi::c_int,
        94 as ::core::ffi::c_int,
        110 as ::core::ffi::c_int,
        130 as ::core::ffi::c_int,
        154 as ::core::ffi::c_int,
        186 as ::core::ffi::c_int,
        226 as ::core::ffi::c_int,
    ];
    let mut gausscof: [[::core::ffi::c_double; 2]; 274] = [
        [0.000000000000000f64, 0.00000000000000f64],
        [0.577350269189626f64, 1.000000000000000f64],
        [0.774596669241483f64, 0.555555555555556f64],
        [0.000000000000000f64, 0.888888888888889f64],
        [0.861136311594053f64, 0.347854845137454f64],
        [0.339981043584856f64, 0.652145154862546f64],
        [0.906179845938664f64, 0.236926885056189f64],
        [0.538469310105683f64, 0.478628670499366f64],
        [0.000000000000000f64, 0.568888888888889f64],
        [0.932469514203152f64, 0.171324492379170f64],
        [0.661209386466265f64, 0.360761573048139f64],
        [0.238619186083197f64, 0.467913934572691f64],
        [0.949107912342759f64, 0.129484966168870f64],
        [0.741531185599394f64, 0.279705391489277f64],
        [0.405845151377397f64, 0.381830050505119f64],
        [0.000000000000000f64, 0.417959183673469f64],
        [0.960289856497536f64, 0.101228536290376f64],
        [0.796666477413627f64, 0.222381034453374f64],
        [0.525532409916329f64, 0.313706645877887f64],
        [0.183434642495650f64, 0.362683783378362f64],
        [0.968160239507626f64, 0.081274388361574f64],
        [0.836031107326636f64, 0.180648160694857f64],
        [0.613371432700590f64, 0.260610696402935f64],
        [0.324253423403809f64, 0.312347077040003f64],
        [0.000000000000000f64, 0.330239355001260f64],
        [0.973906528517172f64, 0.066671344308688f64],
        [0.865063366688985f64, 0.149451349150581f64],
        [0.679409568299024f64, 0.219086362515982f64],
        [0.433395394129247f64, 0.269266719309996f64],
        [0.148874338981631f64, 0.295524224714753f64],
        [0.978228658146057f64, 0.055668567116174f64],
        [0.887062599768095f64, 0.125580369464905f64],
        [0.730152005574049f64, 0.186290210927734f64],
        [0.519096129206812f64, 0.233193764591990f64],
        [0.269543155952345f64, 0.262804544510247f64],
        [0.000000000000000f64, 0.272925086777901f64],
        [0.981560634246719f64, 0.047175336386512f64],
        [0.904117256370475f64, 0.106939325995318f64],
        [0.769902674194305f64, 0.160078328543346f64],
        [0.587317954286617f64, 0.203167426723066f64],
        [0.367831498998180f64, 0.233492536538355f64],
        [0.125233408511469f64, 0.249147045813403f64],
        [0.984183054718588f64, 0.040484004765316f64],
        [0.917598399222978f64, 0.092121499837728f64],
        [0.801578090733310f64, 0.138873510219787f64],
        [0.642349339440340f64, 0.178145980761946f64],
        [0.448492751036447f64, 0.207816047536889f64],
        [0.230458315955135f64, 0.226283180262897f64],
        [0.000000000000000f64, 0.232551553230874f64],
        [0.986283808696812f64, 0.035119460331752f64],
        [0.928434883663574f64, 0.080158087159760f64],
        [0.827201315069765f64, 0.121518570687903f64],
        [0.687292904811685f64, 0.157203167158194f64],
        [0.515248636358154f64, 0.185538397477938f64],
        [0.319112368927890f64, 0.205198463721296f64],
        [0.108054948707344f64, 0.215263853463158f64],
        [0.987992518020485f64, 0.030753241996117f64],
        [0.937273392400706f64, 0.070366047488108f64],
        [0.848206583410427f64, 0.107159220467172f64],
        [0.724417731360170f64, 0.139570677926154f64],
        [0.570972172608539f64, 0.166269205816994f64],
        [0.394151347077563f64, 0.186161000015562f64],
        [0.201194093997435f64, 0.198431485327111f64],
        [0.000000000000000f64, 0.202578241925561f64],
        [0.989400934991650f64, 0.027152459411754f64],
        [0.944575023073233f64, 0.062253523938648f64],
        [0.865631202387832f64, 0.095158511682493f64],
        [0.755404408355003f64, 0.124628971255534f64],
        [0.617876244402644f64, 0.149595988816577f64],
        [0.458016777657227f64, 0.169156519395003f64],
        [0.281603550779259f64, 0.182603415044924f64],
        [0.095012509837637f64, 0.189450610455069f64],
        [0.993128599185094f64, 0.017614007139152f64],
        [0.963971927277913f64, 0.040601429800386f64],
        [0.912234428251325f64, 0.062672048334109f64],
        [0.839116971822218f64, 0.083276741576704f64],
        [0.746331906460150f64, 0.101930119817240f64],
        [0.636053680726515f64, 0.118194531961518f64],
        [0.510867001950827f64, 0.131688638449176f64],
        [0.373706088715419f64, 0.142096109318382f64],
        [0.227785851141645f64, 0.149172986472603f64],
        [0.076526521133497f64, 0.152753387130725f64],
        [0.995187219997021f64, 0.012341229799987f64],
        [0.974728555971309f64, 0.028531388628933f64],
        [0.938274552002732f64, 0.044277438817419f64],
        [0.886415527004401f64, 0.059298584915436f64],
        [0.820001985973902f64, 0.073346481411080f64],
        [0.740124191578554f64, 0.086190161531953f64],
        [0.648093651936975f64, 0.097618652104113f64],
        [0.545421471388839f64, 0.107444270115965f64],
        [0.433793507626045f64, 0.115505668053725f64],
        [0.315042679696163f64, 0.121670472927803f64],
        [0.191118867473616f64, 0.125837456346828f64],
        [0.064056892862605f64, 0.127938195346752f64],
        [0.997263861849481f64, 0.007018610009470f64],
        [0.985611511545268f64, 0.016274394730905f64],
        [0.964762255587506f64, 0.025392065309262f64],
        [0.934906075937739f64, 0.034273862913021f64],
        [0.896321155766052f64, 0.042835898022226f64],
        [0.849367613732569f64, 0.050998059262376f64],
        [0.794483795967942f64, 0.058684093478535f64],
        [0.732182118740289f64, 0.065822222776361f64],
        [0.663044266930215f64, 0.072345794108848f64],
        [0.587715757240762f64, 0.078193895787070f64],
        [0.506899908932229f64, 0.083311924226946f64],
        [0.421351276130635f64, 0.087652093004403f64],
        [0.331868602282127f64, 0.091173878695763f64],
        [0.239287362252137f64, 0.093844399080804f64],
        [0.144471961582796f64, 0.095638720079274f64],
        [0.048307665687738f64, 0.096540088514727f64],
        [0.998237709710559f64, 0.004521277098533f64],
        [0.990726238699457f64, 0.010498284531152f64],
        [0.977259949983774f64, 0.016421058381907f64],
        [0.957916819213791f64, 0.022245849194166f64],
        [0.932812808278676f64, 0.027937006980023f64],
        [0.902098806968874f64, 0.033460195282547f64],
        [0.865959503212259f64, 0.038782167974472f64],
        [0.824612230833311f64, 0.043870908185673f64],
        [0.778305651426519f64, 0.048695807635072f64],
        [0.727318255189927f64, 0.053227846983936f64],
        [0.671956684614179f64, 0.057439769099391f64],
        [0.612553889667980f64, 0.061306242492928f64],
        [0.549467125095128f64, 0.064804013456601f64],
        [0.483075801686178f64, 0.067912045815233f64],
        [0.413779204371605f64, 0.070611647391286f64],
        [0.341994090825758f64, 0.072886582395804f64],
        [0.268152185007253f64, 0.074723169057968f64],
        [0.192697580701371f64, 0.076110361900626f64],
        [0.116084070675255f64, 0.077039818164247f64],
        [0.038772417506050f64, 0.077505947978424f64],
        [0.998771007252426f64, 0.003153346052305f64],
        [0.993530172266350f64, 0.007327553901276f64],
        [0.984124583722826f64, 0.011477234579234f64],
        [0.970591592546247f64, 0.015579315722943f64],
        [0.952987703160430f64, 0.019616160457355f64],
        [0.931386690706554f64, 0.023570760839324f64],
        [0.905879136715569f64, 0.027426509708356f64],
        [0.876572020274247f64, 0.031167227832798f64],
        [0.843588261624393f64, 0.034777222564770f64],
        [0.807066204029442f64, 0.038241351065830f64],
        [0.767159032515740f64, 0.041545082943464f64],
        [0.724034130923814f64, 0.044674560856694f64],
        [0.677872379632663f64, 0.047616658492490f64],
        [0.628867396776513f64, 0.050359035553854f64],
        [0.577224726083972f64, 0.052890189485193f64],
        [0.523160974722233f64, 0.055199503699984f64],
        [0.466902904750958f64, 0.057277292100403f64],
        [0.408686481990716f64, 0.059114839698395f64],
        [0.348755886292160f64, 0.060704439165893f64],
        [0.287362487355455f64, 0.062039423159892f64],
        [0.224763790394689f64, 0.063114192286254f64],
        [0.161222356068891f64, 0.063924238584648f64],
        [0.097004699209462f64, 0.064466164435950f64],
        [0.032380170962869f64, 0.064737696812683f64],
        [0.999305041735772f64, 0.001783280721696f64],
        [0.996340116771955f64, 0.004147033260562f64],
        [0.991013371476744f64, 0.006504457968978f64],
        [0.983336253884625f64, 0.008846759826363f64],
        [0.973326827789910f64, 0.011168139460131f64],
        [0.961008799652053f64, 0.013463047896718f64],
        [0.946411374858402f64, 0.015726030476024f64],
        [0.929569172131939f64, 0.017951715775697f64],
        [0.910522137078502f64, 0.020134823153530f64],
        [0.889315445995114f64, 0.022270173808383f64],
        [0.865999398154092f64, 0.024352702568710f64],
        [0.840629296252580f64, 0.026377469715054f64],
        [0.813265315122797f64, 0.028339672614259f64],
        [0.783972358943341f64, 0.030234657072402f64],
        [0.752819907260531f64, 0.032057928354851f64],
        [0.719881850171610f64, 0.033805161837141f64],
        [0.685236313054233f64, 0.035472213256882f64],
        [0.648965471254657f64, 0.037055128540240f64],
        [0.611155355172393f64, 0.038550153178615f64],
        [0.571895646202634f64, 0.039953741132720f64],
        [0.531279464019894f64, 0.041262563242623f64],
        [0.489403145707052f64, 0.042473515123653f64],
        [0.446366017253464f64, 0.043583724529323f64],
        [0.402270157963991f64, 0.044590558163756f64],
        [0.357220158337668f64, 0.045491627927418f64],
        [0.311322871990210f64, 0.046284796581314f64],
        [0.264687162208767f64, 0.046968182816210f64],
        [0.217423643740007f64, 0.047540165714830f64],
        [0.169644420423992f64, 0.047999388596458f64],
        [0.121462819296120f64, 0.048344762234802f64],
        [0.072993121787799f64, 0.048575467441503f64],
        [0.024350292663424f64, 0.048690957009139f64],
        [0.999553822651630f64, 0.001144950003186f64],
        [0.997649864398237f64, 0.002663533589512f64],
        [0.994227540965688f64, 0.004180313124694f64],
        [0.989291302499755f64, 0.005690922451403f64],
        [0.982848572738629f64, 0.007192904768117f64],
        [0.974909140585727f64, 0.008683945269260f64],
        [0.965485089043799f64, 0.010161766041103f64],
        [0.954590766343634f64, 0.011624114120797f64],
        [0.942242761309872f64, 0.013068761592401f64],
        [0.928459877172445f64, 0.014493508040509f64],
        [0.913263102571757f64, 0.015896183583725f64],
        [0.896675579438770f64, 0.017274652056269f64],
        [0.878722567678213f64, 0.018626814208299f64],
        [0.859431406663111f64, 0.019950610878141f64],
        [0.838831473580255f64, 0.021244026115782f64],
        [0.816954138681463f64, 0.022505090246332f64],
        [0.793832717504605f64, 0.023731882865930f64],
        [0.769502420135041f64, 0.024922535764115f64],
        [0.744000297583597f64, 0.026075235767565f64],
        [0.717365185362099f64, 0.027188227500486f64],
        [0.689637644342027f64, 0.028259816057276f64],
        [0.660859898986119f64, 0.029288369583267f64],
        [0.631075773046871f64, 0.030272321759557f64],
        [0.600330622829751f64, 0.031210174188114f64],
        [0.568671268122709f64, 0.032100498673487f64],
        [0.536145920897131f64, 0.032941939397645f64],
        [0.502804111888784f64, 0.033733214984611f64],
        [0.468696615170544f64, 0.034473120451753f64],
        [0.433875370831756f64, 0.035160529044747f64],
        [0.398393405881969f64, 0.035794393953416f64],
        [0.362304753499487f64, 0.036373749905835f64],
        [0.325664370747701f64, 0.036897714638276f64],
        [0.288528054884511f64, 0.037365490238730f64],
        [0.250952358392272f64, 0.037776364362001f64],
        [0.212994502857666f64, 0.038129711314477f64],
        [0.174712291832646f64, 0.038424993006959f64],
        [0.136164022809143f64, 0.038661759774076f64],
        [0.097408398441584f64, 0.038839651059051f64],
        [0.058504437152420f64, 0.038958395962769f64],
        [0.019511383256793f64, 0.039017813656306f64],
        [0.999689503883230f64, 0.000796792065552f64],
        [0.998364375863181f64, 0.001853960788946f64],
        [0.995981842987209f64, 0.002910731817934f64],
        [0.992543900323762f64, 0.003964554338444f64],
        [0.988054126329623f64, 0.005014202742927f64],
        [0.982517263563014f64, 0.006058545504235f64],
        [0.975939174585136f64, 0.007096470791153f64],
        [0.968326828463264f64, 0.008126876925698f64],
        [0.959688291448742f64, 0.009148671230783f64],
        [0.950032717784437f64, 0.010160770535008f64],
        [0.939370339752755f64, 0.011162102099838f64],
        [0.927712456722308f64, 0.012151604671088f64],
        [0.915071423120898f64, 0.013128229566961f64],
        [0.901460635315852f64, 0.014090941772314f64],
        [0.886894517402420f64, 0.015038721026994f64],
        [0.871388505909296f64, 0.015970562902562f64],
        [0.854959033434601f64, 0.016885479864245f64],
        [0.837623511228187f64, 0.017782502316045f64],
        [0.819400310737931f64, 0.018660679627411f64],
        [0.800308744139140f64, 0.019519081140145f64],
        [0.780369043867433f64, 0.020356797154333f64],
        [0.759602341176647f64, 0.021172939892191f64],
        [0.738030643744400f64, 0.021966644438744f64],
        [0.715676812348967f64, 0.022737069658329f64],
        [0.692564536642171f64, 0.023483399085926f64],
        [0.668718310043916f64, 0.024204841792364f64],
        [0.644163403784967f64, 0.024900633222483f64],
        [0.618925840125468f64, 0.025570036005349f64],
        [0.593032364777572f64, 0.026212340735672f64],
        [0.566510418561397f64, 0.026826866725591f64],
        [0.539388108324357f64, 0.027412962726029f64],
        [0.511694177154667f64, 0.027970007616848f64],
        [0.483457973920596f64, 0.028497411065085f64],
        [0.454709422167743f64, 0.028994614150555f64],
        [0.425478988407300f64, 0.029461089958167f64],
        [0.395797649828908f64, 0.029896344136328f64],
        [0.365696861472313f64, 0.030299915420827f64],
        [0.335208522892625f64, 0.030671376123669f64],
        [0.304364944354496f64, 0.031010332586313f64],
        [0.273198812591049f64, 0.031316425596861f64],
        [0.241743156163840f64, 0.031589330770727f64],
        [0.210031310460567f64, 0.031828758894411f64],
        [0.178096882367618f64, 0.032034456231992f64],
        [0.145973714654896f64, 0.032206204794030f64],
        [0.113695850110665f64, 0.032343822568575f64],
        [0.081297495464425f64, 0.032447163714064f64],
        [0.048812985136049f64, 0.032516118713868f64],
        [0.016276744849602f64, 0.032550614492363f64],
    ];
    let mut i: ::core::ffi::c_int = 0;
    let mut ipoint: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut fraction: ::core::ffi::c_int = 0;
    fraction = 0 as ::core::ffi::c_int;
    if n >= 2 as ::core::ffi::c_int && n <= 16 as ::core::ffi::c_int {
        ipoint = n;
    } else if n > 16 as ::core::ffi::c_int && n <= 24 as ::core::ffi::c_int {
        'port_c_scope_12695: {
            ipoint =
                16 as ::core::ffi::c_int + (n - 16 as ::core::ffi::c_int) / 4 as ::core::ffi::c_int;
            fraction = (n - 16 as ::core::ffi::c_int) % 4 as ::core::ffi::c_int;
        }
    } else if n >= 32 as ::core::ffi::c_int && n <= 48 as ::core::ffi::c_int {
        'port_c_scope_12698: {
            ipoint =
                19 as ::core::ffi::c_int + (n - 32 as ::core::ffi::c_int) / 8 as ::core::ffi::c_int;
            fraction = (n - 32 as ::core::ffi::c_int) % 8 as ::core::ffi::c_int;
        }
    } else if n >= 64 as ::core::ffi::c_int && n <= 96 as ::core::ffi::c_int {
        'port_c_scope_12701: {
            ipoint = 22 as ::core::ffi::c_int
                + (n - 64 as ::core::ffi::c_int) / 16 as ::core::ffi::c_int;
            fraction = (n - 64 as ::core::ffi::c_int) % 16 as ::core::ffi::c_int;
        }
    } else {
        fraction = 1 as ::core::ffi::c_int;
    }
    if fraction == 0 as ::core::ffi::c_int {
        'port_c_scope_11466: {
            index = pointer[(ipoint - 2 as ::core::ffi::c_int) as usize];
            *ncof = (n + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
            'port_c_scope_11475: {
                i = 0 as ::core::ffi::c_int;
                while i <= *ncof - 1 as ::core::ffi::c_int {
                    'port_c_scope_11485: {
                        *x.offset(i as isize) =
                            -gausscof[(index + i) as usize][0 as ::core::ffi::c_int as usize];
                        *w.offset(i as isize) =
                            gausscof[(index + i) as usize][1 as ::core::ffi::c_int as usize];
                    }
                    i += 1;
                }
            }
            *flag = 1 as ::core::ffi::c_int;
        }
    } else {
        *flag = 0 as ::core::ffi::c_int;
    }
    if n % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        'port_c_scope_11303: {
            'port_c_scope_11390: {
                i = 0 as ::core::ffi::c_int;
                while i <= n / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int {
                    'port_c_scope_11394: {
                        *x.offset((n / 2 as ::core::ffi::c_int + i) as isize) = -*x.offset(
                            (n / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int - i) as isize,
                        );
                        *w.offset((n / 2 as ::core::ffi::c_int + i) as isize) = *w.offset(
                            (n / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int - i) as isize,
                        );
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_11304: {
            'port_c_scope_11305: {
                i = 0 as ::core::ffi::c_int;
                while i
                    <= (n - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int
                        - 1 as ::core::ffi::c_int
                {
                    'port_c_scope_11309: {
                        *x.offset(
                            ((n + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int + i) as isize,
                        ) = -*x.offset(
                            ((n - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int
                                - i) as isize,
                        );
                        *w.offset(
                            ((n + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int + i) as isize,
                        ) = *w.offset(
                            ((n - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int
                                - i) as isize,
                        );
                    }
                    i += 1;
                }
            }
        }
    };
}
unsafe extern "C" fn Gauss_Legendre2(
    mut x1: ::core::ffi::c_double,
    mut x2: ::core::ffi::c_double,
    mut x: *mut ::core::ffi::c_double,
    mut w: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut xm: ::core::ffi::c_double = 0.;
    let mut xl: ::core::ffi::c_double = 0.;
    let mut pp: ::core::ffi::c_double = 0.;
    let mut p3: ::core::ffi::c_double = 0.;
    let mut p2: ::core::ffi::c_double = 0.;
    let mut p1: ::core::ffi::c_double = 0.;
    m = (n + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    xm = 0.50f64 * (x2 + x1);
    xl = 0.50f64 * (x2 - x1);
    'port_c_scope_8914: {
        i = 1 as ::core::ffi::c_int;
        while i <= m {
            'port_c_scope_8962: {
                z = cos('port_macro_expr_9183_9190: { PI }
                    * (i as ::core::ffi::c_double - 0.250f64)
                    / (n as ::core::ffi::c_double + 0.50f64));
                loop {
                    'port_c_scope_9049: {
                        p1 = 1.0f64;
                        p2 = 0.0f64;
                        'port_c_scope_9065: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_9112: {
                                    p3 = p2;
                                    p2 = p1;
                                    p1 = ((2.0f64 * j as ::core::ffi::c_double - 1.0f64) * z * p2
                                        - (j as ::core::ffi::c_double - 1.0f64) * p3)
                                        / j as ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                        pp = n as ::core::ffi::c_double * (z * p1 - p2) / (z * z - 1.0f64);
                        z1 = z;
                        z = z1 - p1 / pp;
                    }
                    if !(fabs(z - z1) > 'port_macro_expr_9052_9053: { EPS }) {
                        break;
                    }
                }
                *x.offset(i as isize) = xm - xl * z;
                *x.offset((n + 1 as ::core::ffi::c_int - i) as isize) = xm + xl * z;
                *w.offset(i as isize) = 2.0f64 * xl / ((1.0f64 - z * z) * pp * pp);
                *w.offset((n + 1 as ::core::ffi::c_int - i) as isize) = *w.offset(i as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_8915: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_8919: {
                *x.offset((i - 1 as ::core::ffi::c_int) as isize) = *x.offset(i as isize);
                *w.offset((i - 1 as ::core::ffi::c_int) as isize) = *w.offset(i as isize);
            }
            i += 1;
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub static mut GL_Abscissae: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub static mut FineGL_Abscissae: [::core::ffi::c_double; (super::FineGL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub static mut CoarseGL_Abscissae:
            [::core::ffi::c_double; (super::CoarseGL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub static mut GL_NormK: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub static mut Atom_Symbol: [[::core::ffi::c_char; 4]; super::YOUSO14 as usize];
    }
    unsafe extern "C" {
        pub static mut Atom_Weight: [::core::ffi::c_double; super::YOUSO14 as usize];
    }
    unsafe extern "C" {
        pub static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Comp2Real: [[[dcomplex; (2 * (super::YOUSO36 + 1) + 1) as usize];
            (2 * (super::YOUSO36 + 1) + 1) as usize];
            (super::YOUSO36 + 1) as usize];
    }
    unsafe extern "C" {
        pub static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut List_YOUSO: [::core::ffi::c_int; super::NYOUSO as usize];
    }
    unsafe extern "C" {
        pub static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut filename: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub static mut ref_diff_charge_filename: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub static mut restart_filename: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub static mut DFT_DATA_PATH: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut xanes_gs_file: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_RotMat_for_Real_Func: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier_Projector_Hybridize_Matrix: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub static mut g_exx: *mut EXX_t;
    }
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}

// Original OpenMX macros for provenance-bound physical array types.
pub const CoarseGL_Mesh: ::core::ffi::c_int = 150;
pub const FineGL_Mesh: ::core::ffi::c_int = 1500;
pub const GL_Mesh: ::core::ffi::c_int = 300;
pub const NYOUSO: ::core::ffi::c_int = 60;
pub const YOUSO10: ::core::ffi::c_int = 500;
pub const YOUSO14: ::core::ffi::c_int = 104;
pub const YOUSO36: ::core::ffi::c_int = 14;
const _: ::core::ffi::c_int = self::CoarseGL_Mesh;
const _: [(); 150] = [(); self::CoarseGL_Mesh as usize];
const _: ::core::ffi::c_int = self::FineGL_Mesh;
const _: [(); 1500] = [(); self::FineGL_Mesh as usize];
const _: ::core::ffi::c_int = self::GL_Mesh;
const _: [(); 300] = [(); self::GL_Mesh as usize];
const _: ::core::ffi::c_int = self::NYOUSO;
const _: [(); 60] = [(); self::NYOUSO as usize];
const _: ::core::ffi::c_int = self::YOUSO10;
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: ::core::ffi::c_int = self::YOUSO14;
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: ::core::ffi::c_int = self::YOUSO36;
const _: [(); 14] = [(); self::YOUSO36 as usize];
const _: [(); 302] = [(); (self::GL_Mesh + 2) as usize];
const _: [(); 1502] = [(); (self::FineGL_Mesh + 2) as usize];
const _: [(); 152] = [(); (self::CoarseGL_Mesh + 2) as usize];
const _: [(); 302] = [(); (self::GL_Mesh + 2) as usize];
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: [(); 15] = [(); (self::YOUSO36 + 1) as usize];
const _: [(); 31] = [(); (2 * (self::YOUSO36 + 1) + 1) as usize];
const _: [(); 31] = [(); (2 * (self::YOUSO36 + 1) + 1) as usize];
const _: [(); 60] = [(); self::NYOUSO as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];

// Rust-only optional test access; original private function/body unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
