class org.aswing.plaf.basic.BasicWindowUI extends org.aswing.plaf.WindowUI
{
   var contentPaneBorder;
   static var windowUI;
   function BasicWindowUI()
   {
      super();
      this.contentPaneBorder = org.aswing.UIManager.getBorder("Window.contentPaneBorder");
   }
   static function createInstance(c)
   {
      if(windowUI == null)
      {
         windowUI = new org.aswing.plaf.basic.BasicWindowUI();
      }
      return windowUI;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.JWindow(c);
      this.installDefaults(_loc2_);
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.JWindow(c);
      this.uninstallDefaults(_loc2_);
   }
   function installDefaults(p)
   {
      var _loc2_ = "Window.";
      org.aswing.LookAndFeel.installColorsAndFont(p,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(p,"Window.border");
      org.aswing.LookAndFeel.installBasicProperties(p,_loc2_);
      var _loc4_ = p.getContentPane().getBorder();
      if(_loc4_ === undefined || _loc4_ instanceof org.aswing.plaf.UIResource)
      {
         p.getContentPane().setBorder(this.contentPaneBorder);
      }
   }
   function create(c)
   {
      var _loc2_ = org.aswing.JWindow(c);
      var _loc1_ = org.aswing.UIManager.getColor("Window.modalColor");
      var _loc3_ = _loc2_.getModalMC();
      _loc3_.clear();
      if(_loc1_ == null)
      {
         _loc1_ = new org.aswing.ASColor(0,0);
      }
      var _loc4_ = new org.aswing.graphics.Graphics(_loc3_);
      _loc4_.fillRectangle(new org.aswing.graphics.SolidBrush(_loc1_),0,0,1,1);
      _loc2_.resetModalMC();
   }
   function uninstallDefaults(p)
   {
      org.aswing.LookAndFeel.uninstallBorder(p);
   }
}
