class SimpleProjection
{
   var Offset;
   var TanU;
   var TanV;
   var ViewHeight;
   var ViewWidth;
   function SimpleProjection(ViewWidth, ViewHeight, u, v, offset)
   {
      this.ViewWidth = ViewWidth;
      this.ViewHeight = ViewHeight;
      this.TanU = Math.tan(u);
      this.TanV = Math.tan(v);
      this.Offset = offset;
   }
   function Project(pt)
   {
      var _loc2_ = 2 * pt.Z;
      return new Vector2(pt.X * this.ViewWidth / (this.ViewWidth + _loc2_ * this.TanU) + this.Offset.X,pt.Y * this.ViewHeight / (this.ViewHeight + _loc2_ * this.TanV) + this.Offset.Y);
   }
}
