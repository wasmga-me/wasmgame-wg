class org.aswing.plaf.basic.BasicPanelUI extends org.aswing.plaf.PanelUI
{
   static var panelUI;
   function BasicPanelUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(panelUI == null)
      {
         panelUI = new org.aswing.plaf.basic.BasicPanelUI();
      }
      return panelUI;
   }
   function installUI(c)
   {
      var _loc2_ = org.aswing.JPanel(c);
      this.installDefaults(_loc2_);
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.JPanel(c);
      this.uninstallDefaults(_loc2_);
   }
   function installDefaults(p)
   {
      var _loc1_ = "Panel.";
      org.aswing.LookAndFeel.installColorsAndFont(p,_loc1_ + "background",_loc1_ + "foreground",_loc1_ + "font");
      org.aswing.LookAndFeel.installBorder(p,"Panel.border");
      org.aswing.LookAndFeel.installBasicProperties(p,_loc1_);
   }
   function uninstallDefaults(p)
   {
      org.aswing.LookAndFeel.uninstallBorder(p);
   }
}
