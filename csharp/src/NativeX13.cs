// Generated from capi/include/ricemath_nbody_x13.h and ricemath_nbody_hybrid.h.
using System.Runtime.InteropServices;

namespace RiceMath.Nbody;

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations_tiled_nhp07")]
    internal static partial int AccelerationsTiledNhp07(in double mu, nuint muLen, in double pos, nuint posLen, double softening, nuint tile, ref double acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations_tree_bh86")]
    internal static partial int AccelerationsTreeBh86(in double mu, nuint muLen, in double pos, nuint posLen, double softening, double theta, nint nodes, nuint nodesLen, ref nuint order, nuint orderLen, ref double acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_henon_units_hm86")]
    internal static partial int HenonUnitsHm86(double totalMass, double virialRadius, double g, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_henon_hm86")]
    internal static partial int ToHenonHm86(ref double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, ref double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_physical")]
    internal static partial int ToPhysical(double length, double mass, double time, ref double pos, nuint posLen, ref double vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_from_physical")]
    internal static partial int FromPhysical(double length, double mass, double time, ref double pos, nuint posLen, ref double vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hybrid_c99")]
    internal static partial int HybridC99(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, in double rCrit, nuint rCritLen, ref double q, nuint qLen, ref double v, nuint vLen, ref byte close, nuint closeLen, double dt, uint steps, uint substeps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hybrid_dll98")]
    internal static partial int HybridDll98(in double mu, nuint muLen, ref double pos, nuint posLen, ref double vel, nuint velLen, in double rCrit, nuint rCritLen, ref double q, nuint qLen, ref double v, nuint vLen, ref byte close, nuint closeLen, double dt, uint steps, byte levels, byte substeps, double ratio, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations_tiled_nhp07_f32")]
    internal static partial int AccelerationsTiledNhp07F32(in float mu, nuint muLen, in float pos, nuint posLen, float softening, nuint tile, ref float acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_accelerations_tree_bh86_f32")]
    internal static partial int AccelerationsTreeBh86F32(in float mu, nuint muLen, in float pos, nuint posLen, float softening, float theta, nint nodes, nuint nodesLen, ref nuint order, nuint orderLen, ref float acc, nuint accLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_henon_units_hm86_f32")]
    internal static partial int HenonUnitsHm86F32(float totalMass, float virialRadius, float g, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_henon_hm86_f32")]
    internal static partial int ToHenonHm86F32(ref float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, ref float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_to_physical_f32")]
    internal static partial int ToPhysicalF32(float length, float mass, float time, ref float pos, nuint posLen, ref float vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_from_physical_f32")]
    internal static partial int FromPhysicalF32(float length, float mass, float time, ref float pos, nuint posLen, ref float vel, nuint velLen, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hybrid_c99_f32")]
    internal static partial int HybridC99F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, in float rCrit, nuint rCritLen, ref float q, nuint qLen, ref float v, nuint vLen, ref byte close, nuint closeLen, float dt, uint steps, uint substeps, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_hybrid_dll98_f32")]
    internal static partial int HybridDll98F32(in float mu, nuint muLen, ref float pos, nuint posLen, ref float vel, nuint velLen, in float rCrit, nuint rCritLen, ref float q, nuint qLen, ref float v, nuint vLen, ref byte close, nuint closeLen, float dt, uint steps, byte levels, byte substeps, float ratio, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_nbody_tree_node_size")]
    internal static partial nuint TreeNodeSize();

    [LibraryImport(Lib, EntryPoint = "rm_nbody_tree_node_size_f32")]
    internal static partial nuint TreeNodeSizeF32();

    [LibraryImport(Lib, EntryPoint = "rm_nbody_tree_node_align")]
    internal static partial nuint TreeNodeAlign();

    [LibraryImport(Lib, EntryPoint = "rm_nbody_tree_node_align_f32")]
    internal static partial nuint TreeNodeAlignF32();
}
