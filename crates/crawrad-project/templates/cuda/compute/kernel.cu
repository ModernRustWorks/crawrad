// What runs on the card. Every point of the picture runs this at the same time as thousands
// of others, each with its own number.

struct View {
    float left, top, step;
    unsigned width, height, limit;
};

extern "C" __global__ void mandelbrot(View view, unsigned *turns) {
    unsigned x = blockIdx.x * blockDim.x + threadIdx.x;
    unsigned y = blockIdx.y * blockDim.y + threadIdx.y;
    if (x >= view.width || y >= view.height) return;

    float real = view.left + view.step * (float)x;
    float imaginary = view.top + view.step * (float)y;
    float a = 0.0f, b = 0.0f;
    unsigned turn = 0;
    while (turn < view.limit && a * a + b * b <= 4.0f) {
        float next = a * a - b * b + real;
        b = 2.0f * a * b + imaginary;
        a = next;
        turn++;
    }
    turns[y * view.width + x] = turn;
}
