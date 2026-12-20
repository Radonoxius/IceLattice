//////////////////////////////////////////////////////////////////////////////
// ahb5_to_avalon_mm.v
//
// Single-transfer AHB5-to-Avalon-MM adapter for Hazard3 v1.1.1.
//
// All physical address and data buses remain 32 bits.
// The full 32-bit AHB address is passed directly to Avalon.
//
// rst_n     : Avalon-side active-low reset.
// ahb_rst_n : AHB/CPU-side active-low reset.
// The adapter state resets if either reset is asserted.
//////////////////////////////////////////////////////////////////////////////

module ahb5_to_avalon_mm #(
    parameter integer HEXOKAY_VALUE = 1
)(
    input  wire        clk,

    // Independent active-low resets
    input  wire        rst_n,
    input  wire        ahb_rst_n,

    // Hazard3 AHB5 manager-side interface: fixed 32-bit address/data
    input  wire [31:0] haddr,
    input  wire [2:0]  hburst,
    input  wire [2:0]  hsize,
    input  wire [1:0]  htrans,
    input  wire        hwrite,
    input  wire [31:0] hwdata,
    input  wire [3:0]  hprot,
    input  wire        hmastlock,

    output wire [31:0] hrdata,
    output wire        hready,
    output wire        hresp,
    output wire        hexokay,

    // Avalon-MM manager-side interface: fixed 32-bit address/data
    output wire [31:0] avm_address,
    output wire        avm_read,
    output wire        avm_write,
    output wire [3:0]  avm_byteenable,
    output wire [31:0] avm_writedata,
    output wire [4:0]  avm_burstcount,

    input  wire [31:0] avm_readdata,
    input  wire        avm_waitrequest,
    input  wire        avm_readdatavalid
);

    localparam [2:0] ST_IDLE      = 3'd0;
    localparam [2:0] ST_WRITE     = 3'd1;
    localparam [2:0] ST_READ_CMD  = 3'd2;
    localparam [2:0] ST_READ_WAIT = 3'd3;
    localparam [2:0] ST_READ_DONE = 3'd4;
    localparam [2:0] ST_ERROR_1   = 3'd5;
    localparam [2:0] ST_ERROR_2   = 3'd6;

    reg [2:0]  state;
    reg [31:0] address_reg;
    reg [3:0]  byteenable_reg;
    reg [31:0] read_data_reg;

    wire bridge_rst_n;
    wire ahb_slot_ready;
    wire ahb_transfer_valid;
    wire transfer_size_valid;
    wire ahb_read_launch;
    wire [3:0] ahb_byteenable;

    assign bridge_rst_n = rst_n & ahb_rst_n;

    // Hazard3 accesses supported here are byte, halfword and word transfers.
    // Reject unsupported sizes or naturally misaligned halfword/word access.
    assign transfer_size_valid =
        (hsize == 3'b000) ||
        ((hsize == 3'b001) && (haddr[0] == 1'b0)) ||
        ((hsize == 3'b010) && (haddr[1:0] == 2'b00));

    assign ahb_slot_ready =
        (state == ST_IDLE) ||
        ((state == ST_WRITE) && !avm_waitrequest) ||
        (state == ST_READ_DONE) ||
        (state == ST_ERROR_2);

    // NONSEQ and SEQ indicate a valid AHB transfer.
    assign ahb_transfer_valid = htrans[1];

    // Reads can be presented to Avalon in the same cycle that the idle bridge
    // accepts their AHB address phase. Writes still wait for the AHB data phase.
    // NOTE: this combinational launch is ONLY valid from ST_IDLE. A read whose
    // address phase is accepted from any other state (ST_WRITE, ST_READ_DONE,
    // ST_ERROR_2) is issued from ST_READ_CMD on the following cycle.
    assign ahb_read_launch = (state == ST_IDLE) && ahb_transfer_valid &&
                             !hwrite && transfer_size_valid;

    assign hready = bridge_rst_n && ahb_slot_ready;

    // AHB ERROR response is presented over two cycles: not-ready, then ready.
    assign hresp = bridge_rst_n &&
                   ((state == ST_ERROR_1) || (state == ST_ERROR_2));

    assign hexokay = bridge_rst_n && (HEXOKAY_VALUE != 0);
    assign hrdata = bridge_rst_n ? read_data_reg : 32'b0;

    // Preserve the complete 32-bit address.
    assign avm_address = ahb_read_launch ? haddr : address_reg;

    assign avm_read = bridge_rst_n && ((state == ST_READ_CMD) || ahb_read_launch);
    assign avm_write = bridge_rst_n && (state == ST_WRITE);
    assign avm_writedata = hwdata;
    assign avm_byteenable = bridge_rst_n ?
                            (ahb_read_launch ? ahb_byteenable : byteenable_reg) :
                            4'b0000;
    assign avm_burstcount = 5'd1;

    function [3:0] gen_byteenable;
        input [2:0] size;
        input [31:0] addr;
        begin
            case (size)
                3'b000: gen_byteenable = 4'b0001 << addr[1:0];
                3'b001: gen_byteenable = addr[1] ? 4'b1100 : 4'b0011;
                3'b010: gen_byteenable = 4'b1111;
                default: gen_byteenable = 4'b0000;
            endcase
        end
    endfunction

    assign ahb_byteenable = gen_byteenable(hsize, haddr);

    always @(posedge clk or negedge bridge_rst_n) begin
        if (!bridge_rst_n) begin
            state          <= ST_IDLE;
            address_reg    <= 32'b0;
            byteenable_reg <= 4'b0000;
            read_data_reg  <= 32'b0;
        end else begin
            if (state == ST_ERROR_1) begin
                state <= ST_ERROR_2;
            end else if (ahb_slot_ready) begin
                // Complete the previous transfer and optionally capture the
                // next pipelined AHB address phase.
                if (ahb_transfer_valid) begin
                    if (!transfer_size_valid) begin
                        // Reject unsupported or misaligned accesses.
                        state <= ST_ERROR_1;
                    end else begin
                        address_reg    <= haddr;
                        byteenable_reg <= gen_byteenable(hsize, haddr);

                        if (hwrite) begin
                            state <= ST_WRITE;
                        end else if (state == ST_IDLE) begin
                            // Read was launched combinationally this cycle.
                            if (avm_waitrequest) begin
                                // Not accepted yet: keep holding it in READ_CMD.
                                state <= ST_READ_CMD;
                            end else if (avm_readdatavalid) begin
                                read_data_reg <= avm_readdata;
                                state <= ST_READ_DONE;
                            end else begin
                                state <= ST_READ_WAIT;
                            end
                        end else begin
                            // Coming from ST_WRITE / ST_READ_DONE / ST_ERROR_2:
                            // no Avalon read has been issued yet, so issue it
                            // from ST_READ_CMD next cycle.
                            state <= ST_READ_CMD;
                        end
                    end
                end else begin
                    state <= ST_IDLE;
                end
            end else begin
                case (state)
                    ST_READ_CMD: begin
                        // Hold read/address/byteenable until Avalon accepts it.
                        if (!avm_waitrequest) begin
                            if (avm_readdatavalid) begin
                                read_data_reg <= avm_readdata;
                                state <= ST_READ_DONE;
                            end else begin
                                state <= ST_READ_WAIT;
                            end
                        end
                    end

                    ST_READ_WAIT: begin
                        if (avm_readdatavalid) begin
                            read_data_reg <= avm_readdata;
                            state <= ST_READ_DONE;
                        end
                    end

                    default: begin
                        // ST_WRITE remains asserted while waitrequest is high.
                    end
                endcase
            end
        end
    end

    // hburst, hprot and hmastlock are unused. This adapter supports
    // single transfers, does not implement locked transfers or an exclusive
    // monitor, and returns an AHB ERROR for unsupported accesses.

endmodule
