class org.aswing.plaf.basic.icon.ArrowIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var arrow;
   var background;
   var darkShadow;
   var height;
   var highlight;
   var shadow;
   var width;
   function ArrowIcon(arrow, size, background, shadow, darkShadow, highlight)
   {
      this.arrow = arrow;
      this.width = size;
      this.height = size;
      this.background = background;
      this.shadow = shadow;
      this.darkShadow = darkShadow;
      this.highlight = highlight;
   }
   function getIconWidth()
   {
      return this.width;
   }
   function getIconHeight()
   {
      return this.height;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc4_ = new org.aswing.geom.Point(com.getWidth() / 2,com.getHeight() / 2);
      var _loc2_ = this.width;
      var _loc6_ = new Array();
      _loc6_.push(_loc4_.nextPoint(this.arrow,_loc2_ / 2 / 2));
      var _loc3_ = _loc4_.nextPoint(this.arrow + 3.141592653589793,_loc2_ / 2 / 2);
      _loc6_.push(_loc3_.nextPoint(this.arrow - 1.5707963267948966,_loc2_ / 2));
      _loc6_.push(_loc3_.nextPoint(this.arrow + 1.5707963267948966,_loc2_ / 2));
      var _loc5_ = new Array();
      _loc5_.push(_loc4_.nextPoint(this.arrow,_loc2_ / 2 / 2 - 1));
      _loc3_ = _loc4_.nextPoint(this.arrow + 3.141592653589793,_loc2_ / 2 / 2 - 1);
      _loc5_.push(_loc3_.nextPoint(this.arrow - 1.5707963267948966,_loc2_ / 2 - 2));
      _loc5_.push(_loc3_.nextPoint(this.arrow + 1.5707963267948966,_loc2_ / 2 - 2));
      g.fillPolygon(new org.aswing.graphics.SolidBrush(this.darkShadow),_loc6_);
      g.fillPolygon(new org.aswing.graphics.SolidBrush(this.shadow),_loc5_);
   }
   function uninstallIcon(com)
   {
   }
}
