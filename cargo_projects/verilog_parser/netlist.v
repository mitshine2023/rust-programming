module simple_and (a, b, y);
  input a, b;
  output y;
  wire n1;

  and U1 (n1, a, b);
  not U2 (y, n1);
endmodule
