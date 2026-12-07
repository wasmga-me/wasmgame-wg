class org.aswing.overflow.GrayFilteredIcon extends org.aswing.overflow.ComponentDecorator implements org.aswing.Icon
{
   var filterTranform;
   var icon;
   static var DEFAULT_GRAY = 50;
   function GrayFilteredIcon(icon, gray)
   {
      super();
      this.icon = icon;
      if(gray == undefined)
      {
         gray = DEFAULT_GRAY;
      }
      this.filterTranform = {ra:gray,rb:0,ga:gray,gb:0,ba:gray,bb:0,aa:gray,ab:0};
   }
   function getIconWidth()
   {
      return this.icon.getIconWidth();
   }
   function getIconHeight()
   {
      return this.icon.getIconHeight();
   }
   function createDecorateMC(c)
   {
      var _loc3_ = super.createDecorateMC(c);
      var _loc4_ = new Color(_loc3_);
      _loc4_.setTransform(this.filterTranform);
      return _loc3_;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc2_ = this.getCreateDecorateMC(com);
      _loc2_.clear();
      var _loc3_ = new org.aswing.graphics.Graphics(_loc2_);
      this.icon.paintIcon(com,_loc3_,x,y);
   }
   function uninstallIcon(com)
   {
      this.icon.uninstallIcon(com);
      this.removeDecorateMC(com);
   }
}
