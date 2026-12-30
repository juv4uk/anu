// Feeds the farm with the inputs of work.anu as fast as it takes them, puts the answers back by
// their tags and prints them as tb.sv does.
`timescale 1ns/1ns
module tb;
    parameter N = 8;
    reg clk = 0, rst = 1, in_valid = 0;
    reg [15:0] in_tag;
    reg [31:0] in_x;
    wire in_ready, out_valid, out_bad;
    wire [15:0] out_tag;
    wire [31:0] out_y;
    farm #(.N(N)) it(.clk(clk), .rst(rst), .in_valid(in_valid), .in_ready(in_ready), .in_tag(in_tag),
        .in_x(in_x), .out_valid(out_valid), .out_ready(1'b1), .out_tag(out_tag), .out_bad(out_bad), .out_y(out_y));
    always #10 clk = ~clk;
    reg [32:0] answer [0:63];
    integer asked = 0, got = 0, clocks = 0, i;
    initial begin
        @(negedge clk); @(negedge clk) rst = 0;
        while (got < 64) begin
            in_valid = asked < 64; in_tag = asked; in_x = 1 + asked * 1543;
            #1;
            if (out_valid) begin answer[out_tag] = {out_bad, out_y}; got = got + 1; end
            if (in_valid && in_ready) asked = asked + 1;
            @(negedge clk) clocks = clocks + 1;
        end
        for (i = 0; i < 64; i = i + 1) $display("%0d %0d", answer[i][32], answer[i][32] ? 0 : answer[i][31:0]);
        $fwrite(32'h8000_0002, "clocks %0d\n", clocks);
        $finish;
    end
endmodule
