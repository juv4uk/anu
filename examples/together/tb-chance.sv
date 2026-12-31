// Asks the pipeline the questions of a program of chance.anu and prints the answers in their order: 1 where
// Anu would have stopped. With LAZY they are taken only now and then.
module tb;
    parameter LAZY = 0;
    reg clk = 0, rst = 1;
    always #5 clk = ~clk;
    reg [31:0] x = 1;
    reg [15:0] chance = 1;
    integer asked = 0, got = 0, clocks = 0;
    wire in_ready, out_valid, out_bad;
    wire [63:0] out_y;
    wire out_ready = LAZY == 0 || chance[0];
    pipe it(.clk(clk), .rst(rst), .in_valid(!rst && asked < 200), .in_ready(in_ready), .in_tag(16'd0), .in_x(x),
        .out_valid(out_valid), .out_ready(out_ready), .out_tag(), .out_bad(out_bad), .out_y(out_y));
    always @(negedge clk) begin
        rst <= clocks < 4;
        clocks = clocks + 1;
        chance <= {chance[14:0], chance[15] ^ chance[13] ^ chance[12] ^ chance[10]};
        if (clocks == 100000) begin $display("silence"); $finish; end
    end
    always @(posedge clk) if (!rst) begin
        if (in_ready && asked < 200) begin
            asked <= asked + 1;
            x <= (x * 5 + 12347) % 800000003;
        end
        if (out_valid && out_ready) begin
            if (out_bad) $display("1"); else $display("0 %0d", $signed(out_y));
            got = got + 1;
            if (got == 200) $finish;
        end
    end
endmodule
