class org.aswing.plaf.basic.BasicTextComponentUI extends org.aswing.plaf.TextUI
{
   function BasicTextComponentUI()
   {
      super();
   }
   function getPropertyPrefix()
   {
      return "";
   }
   function installUI(c)
   {
      super.installUI(c);
      var _loc3_ = org.aswing.JTextComponent(c);
      this.installDefaults(_loc3_);
      this.installListeners(_loc3_);
   }
   function installDefaults(b)
   {
      var _loc2_ = this.getPropertyPrefix();
      org.aswing.LookAndFeel.installColorsAndFont(b,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(b,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(b,this.getPropertyPrefix());
   }
   function installListeners(b)
   {
   }
   function uninstallUI(c)
   {
      super.uninstallUI(c);
      var _loc3_ = org.aswing.JTextComponent(c);
      this.uninstallDefaults(_loc3_);
      this.uninstallListeners(_loc3_);
   }
   function uninstallDefaults(b)
   {
      org.aswing.LookAndFeel.uninstallBorder(b);
   }
   function uninstallListeners(b)
   {
   }
   function paint(c, g, r)
   {
      super.paint(c,g,r);
   }
   function getMinimumSize(c)
   {
      return c.getInsets().getOutsideSize();
   }
   function getMaximumSize(c)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
}
