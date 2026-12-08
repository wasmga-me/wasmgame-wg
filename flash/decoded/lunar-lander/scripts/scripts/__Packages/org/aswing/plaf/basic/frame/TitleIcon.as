class org.aswing.plaf.basic.frame.TitleIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   static var instance;
   static var width = 16;
   static var height = 12;
   function TitleIcon()
   {
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.frame.TitleIcon();
      }
      return instance;
   }
   function getIconWidth()
   {
      return width + 2;
   }
   function getIconHeight()
   {
      return height;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc8_ = org.aswing.UIManager.getColor("Frame.activeCaptionBorder");
      var _loc9_ = new org.aswing.ASColor(16777215);
      x += 2;
      var _loc4_ = width / 4;
      var _loc5_ = 2 * height / 3;
      var _loc6_ = width / 2;
      var _loc7_ = height;
      var _loc10_ = width;
      var _loc1_ = new Array();
      _loc1_.push(new org.aswing.geom.Point(x,y));
      _loc1_.push(new org.aswing.geom.Point(x + _loc4_,y + _loc7_));
      _loc1_.push(new org.aswing.geom.Point(x + _loc6_,y + _loc5_));
      _loc1_.push(new org.aswing.geom.Point(x + _loc4_ * 3,y + _loc7_));
      _loc1_.push(new org.aswing.geom.Point(x + _loc10_,y));
      _loc1_.push(new org.aswing.geom.Point(x + _loc6_,y + _loc5_));
      g.drawPolygon(new org.aswing.graphics.Pen(_loc8_,2),_loc1_);
      g.fillPolygon(new org.aswing.graphics.SolidBrush(_loc9_),_loc1_);
   }
   function uninstallIcon(com)
   {
   }
}
