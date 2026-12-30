// N copies of the module work side by side behind one queue: give x with a tag when in_ready, take
// the answer later with the same tag. Answers come in the order they are ready, not the order asked.
// bad travels with its answer. rst forgets everything in flight.
`timescale 1ns/1ns
module farm #(parameter N = 8, parameter TAG = 16) (
    input clk, input rst,
    input in_valid, output reg in_ready, input [TAG-1:0] in_tag, input [31:0] in_x,
    output reg out_valid, input out_ready,
    output reg [TAG-1:0] out_tag, output reg out_bad, output reg [31:0] out_y);

    reg [N-1:0] busy;
    reg [TAG-1:0] tag [0:N-1];
    wire [N-1:0] done, bad;
    wire [31:0] y [0:N-1];
    reg [N-1:0] give, taken;
    integer i;

    // The first free unit takes the question; the first finished one gives its answer.
    always @* begin
        in_ready = 0; give = 0;
        out_valid = 0; taken = 0; out_tag = 0; out_bad = 0; out_y = 0;
        for (i = 0; i < N; i = i + 1) begin
            if (!busy[i] && !in_ready) begin in_ready = 1; give[i] = in_valid; end
            if (busy[i] && done[i] && !out_valid) begin
                out_valid = 1; taken[i] = out_ready;
                out_tag = tag[i]; out_bad = bad[i]; out_y = y[i];
            end
        end
    end

    always @(posedge clk)
        if (rst) busy <= 0;
        else begin
            busy <= (busy | give) & ~taken;
            for (i = 0; i < N; i = i + 1) if (give[i]) tag[i] <= in_tag;
        end

    genvar k;
    generate for (k = 0; k < N; k = k + 1) begin : unit
        work it(.clk(clk), .start(give[k]), .x(in_x), .done(done[k]), .bad(bad[k]), .y(y[k]));
    end endgenerate
endmodule
