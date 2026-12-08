class org.aswing.plaf.basic.BasicViewportUI extends org.aswing.plaf.ViewportUI
{
   static var viewportUI;
   function BasicViewportUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(viewportUI == null)
      {
         viewportUI = new org.aswing.plaf.basic.BasicViewportUI();
      }
      return viewportUI;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.overflow.JViewport(c);
      this.installDefaults(_loc2_);
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.overflow.JViewport(c);
      this.uninstallDefaults(_loc2_);
   }
   function installDefaults(p)
   {
      var _loc1_ = "Viewport.";
      org.aswing.LookAndFeel.installColorsAndFont(p,_loc1_ + "background",_loc1_ + "foreground",_loc1_ + "font");
      org.aswing.LookAndFeel.installBorder(p,"Viewport.border");
      org.aswing.LookAndFeel.installBasicProperties(p,_loc1_);
   }
   function uninstallDefaults(p)
   {
      org.aswing.LookAndFeel.uninstallBorder(p);
   }
}
