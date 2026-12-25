generic
   type Real is digits <>;
package Ricemath_Mie.Uncertain with SPARK_Mode => Off is
   --  SPARK is off: the propagation uses floating-point arithmetic.
   --  Measured inputs, results with gradients and notes. The plain calls do
   --  not change: the overloads of the functions in this binding only add.

   Input_Count : constant := 3;

   --  The inputs of the Rayleigh functions, in plain argument order. Input_M
   --  is the modulus of the index, used only in notes.
   --  The names after Input_M name the inputs of the other functions; a note
   --  names the input by its own name, and Check_Std_Devs by its position.
   type Input_Name is
     (Input_X,
      Input_M_Re,
      Input_M_Im,
      Input_M,
      Input_G,
      Input_Mu,
      Input_U,
      Input_Q,
      Input_Radius,
      Input_C,
      Input_Wavelength,
      Input_N_Medium,
      Input_Q_Ext,
      Input_Density);

   function Image (Name : Input_Name) return String;

   --  Std_Dev 0 means exact. Value is checked by the function that gets it.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   function Exact (Value : Real) return Measured
   is ((Value => Value, Std_Dev => 0.0));

   type Measured_Complex is record
      Re, Im : Measured;
   end record;

   type Note_Kind is (No_Note, Near_Limit);

   --  Near_Limit: the input leaves its range within 2 standard deviations, or
   --  a seam is within reach. Input names the input.
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Input_Name := Input_X;
   end record;

   type Gradient is array (1 .. Input_Count) of Real;
   type Wide_Gradient is array (1 .. Input_Count) of Long_Float;
   type Std_Devs is array (1 .. Input_Count) of Real;
   type Correlation is array (1 .. Input_Count, 1 .. Input_Count) of Real;

   --  The default: independent inputs.
   Identity : constant Correlation :=
     [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

   type Unavailable_Reason is
     (Is_Available, Jump, Gradient_Not_Finite, Std_Dev_Not_Finite);

   --  One output: value, standard deviation, the full gradient (also for exact
   --  inputs) and its own note. When Reason is not Is_Available the output has
   --  no value: Nominal and Deviation raise Unavailable_Error.
   type Output is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
      Grad    : Gradient := [others => 0.0];
      Note    : Uncertain.Note;
      Reason  : Unavailable_Reason := Gradient_Not_Finite;
      Seam    : Input_Name := Input_X;
   end record;

   Std_Dev_Error     : exception;  --  a std_dev is negative, infinite or NaN
   Correlation_Error : exception;  --  the correlation matrix is not valid
   Unavailable_Error : exception;  --  the output has no value

   function Is_Available (Item : Output) return Boolean
   is (Item.Reason = Is_Available);
   function Nominal (Item : Output) return Real;
   function Deviation (Item : Output) return Real;
   function Reason_Text (Item : Output) return String;

   --  "value +/- std_dev", and " (near_limit: x)" with a note.
   function Image (Item : Output) return String;

   --  Raises Std_Dev_Error naming the first bad input.
   procedure Check_Std_Devs (Sd : Std_Devs);
   --  Raises Correlation_Error: not symmetric, a diagonal other than 1, an
   --  entry outside -1 .. 1, or not positive semidefinite.
   procedure Check_Correlation (R : Correlation);

   --  One side of a seam: the output value and the complete gradient there.
   type Branch is record
      Value : Long_Float := 0.0;
      Grad  : Wide_Gradient := [others => 0.0];
   end record;
   type Branch_Array is array (Positive range <>) of Branch;
   Max_Branches : constant := 4;

   --  One output to propagate. Sides (1) is the side the plain call picks;
   --  Side_Count is 0 when there is no seam.
   type Spec is record
      Value      : Real := 0.0;
      Grad       : Wide_Gradient := [others => 0.0];
      Side_Count : Natural range 0 .. Max_Branches := 0;
      Sides      : Branch_Array (1 .. Max_Branches);
      Seam       : Input_Name := Input_X;
      Warning    : Note;
   end record;
   type Spec_Array is array (Positive range <>) of Spec;
   type Output_Array is array (Positive range <>) of Output;

   --  The standard deviations are checked first, then the correlation. At a
   --  seam, u is the largest propagated standard deviation over all sides and
   --  s the largest step to Sides (1). If s <= 0.01*u the output carries a
   --  Near_Limit note naming the seam, reports u+s and scales the gradient
   --  by (u+s)/u (only when u is not 0). A larger step is a jump: the output
   --  is unavailable. When no output is available, Unavailable_Error is
   --  raised.
   function Propagate
     (Specs : Spec_Array; Sd : Std_Devs; R : Correlation := Identity)
      return Output_Array;

   --  One output from a value, its full gradient and a warning (no seam).
   --  Functions with fewer than 3 inputs pass 0 for the missing standard
   --  deviations and gradient entries. Raises Unavailable_Error like
   --  Propagate.
   procedure Evaluate
     (Value   : Real;
      Grad    : Wide_Gradient;
      Warning : Note;
      Sd      : Std_Devs;
      R       : Correlation;
      Result  : out Output);

   --  The note rule for x, m_re, m_im and (with With_Modulus) the modulus.
   function Near_Limit_Note
     (Values : Wide_Gradient; Sd : Wide_Gradient; With_Modulus : Boolean)
      return Note;

   --  True when Value plus or minus 2*Sd leaves [Lo, Hi]; Open excludes the
   --  bounds.
   function Near
     (Value, Sd, Lo, Hi : Long_Float; Open : Boolean) return Boolean;
end Ricemath_Mie.Uncertain;
