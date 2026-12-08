class org.aswing.plaf.basic.icon.SolidArrowIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var arrow;
   var color;
   var height;
   var width;
   function SolidArrowIcon(arrow, size, color)
   {
      this.arrow = arrow;
      this.width = size;
      this.height = size;
      this.color = color;
   }
   function getIconWidth()
   {
      return this.width;
   }
   function getIconHeight()
   {
      return this.height;
   }
   function setArrow(arrow)
   {
      this.arrow = arrow;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc5_ = new org.aswing.geom.Point(x + this.width / 2,y + this.height / 2);
      var _loc3_ = this.width;
      var _loc2_ = new Array();
      _loc2_.push(_loc5_.nextPoint(this.arrow,_loc3_ / 2 / 2));
      var _loc4_ = _loc5_.nextPoint(this.arrow + 3.141592653589793,_loc3_ / 2 / 2);
      _loc2_.push(_loc4_.nextPoint(this.arrow - 1.5707963267948966,_loc3_ / 2));
      _loc2_.push(_loc4_.nextPoint(this.arrow + 1.5707963267948966,_loc3_ / 2));
      g.fillPolygon(new org.aswing.graphics.SolidBrush(this.color),_loc2_);
   }
   function uninstallIcon(com)
   {
   }
}
