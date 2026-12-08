class org.aswing.graphics.Pen
{
   var _alpha;
   var _color;
   var _thickness;
   function Pen(color, thickness, alpha)
   {
      if(color instanceof org.aswing.ASColor)
      {
         this._thickness = thickness != undefined ? thickness : 0;
         this.setASColor(org.aswing.ASColor(color));
      }
      else
      {
         this._color = color != undefined ? Number(color) : org.aswing.ASColor.BLACK.getRGB();
         this._thickness = thickness != undefined ? thickness : 0;
         this._alpha = alpha != undefined ? Number(alpha) : 100;
      }
   }
   function getColor()
   {
      return this._color;
   }
   function setColor(color)
   {
      this._color = color;
   }
   function getThickness()
   {
      return this._thickness;
   }
   function setThickness(thickness)
   {
      this._thickness = thickness;
   }
   function getAlpha()
   {
      return this._alpha;
   }
   function setAlpha(alpha)
   {
      this._alpha = alpha;
   }
   function setTo(target)
   {
      target.lineStyle(this._thickness,this._color,this._alpha);
   }
   function setASColor(color)
   {
      if(color != null)
      {
         this._color = color.getRGB();
         this._alpha = color.getAlpha();
      }
   }
   function getASColor()
   {
      return new org.aswing.ASColor(this._color,this._alpha);
   }
}
