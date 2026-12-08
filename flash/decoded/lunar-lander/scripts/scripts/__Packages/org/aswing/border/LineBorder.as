class org.aswing.border.LineBorder extends org.aswing.border.DecorateBorder
{
   var color;
   var round;
   var thickness;
   function LineBorder(interior, color, thickness, round)
   {
      super(interior);
      this.color = color != undefined ? color : org.aswing.ASColor.BLACK;
      this.thickness = thickness != undefined ? thickness : 1;
      this.round = round != undefined ? round : 0;
      this.round = Math.max(0,this.round);
   }
   function paintBorderImp(c, g, b)
   {
      var _loc3_ = this.thickness;
      if(this.round <= 0)
      {
         g.drawRectangle(new org.aswing.graphics.Pen(this.color,this.thickness),b.x + _loc3_ / 2,b.y + _loc3_ / 2,b.width - _loc3_,b.height - _loc3_);
      }
      else
      {
         g.fillRoundRectRingWithThickness(new org.aswing.graphics.SolidBrush(this.color),b.x,b.y,b.width,b.height,this.round,_loc3_);
      }
   }
   function getBorderInsetsImp(c, bounds)
   {
      var _loc2_ = Math.ceil(this.thickness + this.round - this.round * 0.707106781186547);
      return new org.aswing.Insets(_loc2_,_loc2_,_loc2_,_loc2_);
   }
   function getColor()
   {
      return this.color;
   }
   function setColor(color)
   {
      this.color = color;
   }
   function getThickness()
   {
      return this.thickness;
   }
   function setThickness(thickness)
   {
      this.thickness = thickness;
   }
   function getRound()
   {
      return this.round;
   }
   function setRound(round)
   {
      this.round = round;
   }
}
