# M91/T91.59 (R-scripts-gates-4): a software leg whose FULGURITE_BACKEND was
# ignored ran on the GPU and compared the GPU with itself. With the backend
# check reduced to "any backend line", the selftest's software-on-GPU case
# must be accepted -- and named.
CHECK='./scripts/gpu_parity.sh --selftest'
EXPECT='require_backend a software -> ok \(want refused\)'
plant() {
    replace scripts/gpu_parity.sh '"gpu:fulgurite: gpu ("*|"software:fulgurite: software (softbuffer)") ;;' '*:fulgurite:*) ;;'
}
