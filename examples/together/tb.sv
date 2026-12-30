// Runs the circuit on the inputs of work.anu and prints "bad value" for each, then the clocks.
`timescale 1ns/1ns
module tb;
    reg clk = 0, start = 0;
    reg [31:0] x;
    wire done, bad;
    wire [31:0] y;
    work it(.clk(clk), .start(start), .x(x), .done(done), .bad(bad), .y(y));
    always #10 clk = ~clk;
    integer i, clocks = 0;
    initial begin
        for (i = 0; i < 64; i = i + 1) begin
            @(negedge clk) x = 1 + i * 1543; start = 1;
            @(negedge clk) start = 0;
            while (!done) @(negedge clk) clocks = clocks + 1;
            $display("%0d %0d", bad, bad ? 0 : y);
        end
        $fwrite(32'h8000_0002, "clocks %0d\n", clocks);
        $finish;
    end
endmodule
