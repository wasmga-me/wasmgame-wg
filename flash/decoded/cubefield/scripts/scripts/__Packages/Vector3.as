class Vector3
{
   var X;
   var Y;
   var Z;
   function Vector3(x, y, z)
   {
      this.X = x;
      this.Y = y;
      this.Z = z;
   }
   static function Add(a, b)
   {
      return new Vector3(a.X + b.X,a.Y + b.Y,a.Z + b.Z);
   }
}
