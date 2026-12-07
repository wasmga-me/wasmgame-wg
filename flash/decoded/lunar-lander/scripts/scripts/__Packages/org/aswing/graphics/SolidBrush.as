class org.aswing.graphics.SolidBrush implements org.aswing.graphics.Brush
{
   var alpha;
   var color;
   function SolidBrush(color, alpha)
   {
      if(color instanceof org.aswing.ASColor)
      {
         this.setASColor(org.aswing.ASColor(color));
      }
      else
      {
         this.color = color != undefined ? Number(color) : org.aswing.ASColor.BLACK.getRGB();
         this.alpha = alpha != undefined ? Number(alpha) : 100;
      }
   }
   function getColor()
   {
      return this.color;
   }
   function setColor(color)
   {
      if(color != null)
      {
         this.color = color;
      }
   }
   function setAlpha(alpha)
   {
      if(alpha != null)
      {
         this.alpha = alpha;
      }
   }
   function getAlpha()
   {
      return this.alpha;
   }
   function beginFill(target)
   {
      target.beginFill(this.color,this.alpha);
   }
   function endFill(target)
   {
      target.endFill();
   }
   function setASColor(color)
   {
      if(color != null)
      {
         this.color = color.getRGB();
         this.alpha = color.getAlpha();
      }
   }
}
