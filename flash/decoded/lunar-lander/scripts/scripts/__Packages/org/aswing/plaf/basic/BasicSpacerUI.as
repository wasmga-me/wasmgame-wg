class org.aswing.plaf.basic.BasicSpacerUI extends org.aswing.plaf.SpacerUI
{
   static var basicSpacerUI;
   function BasicSpacerUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(basicSpacerUI == null)
      {
         basicSpacerUI = new org.aswing.plaf.basic.BasicSpacerUI();
      }
      return basicSpacerUI;
   }
   function installUI(c)
   {
      this.installDefaults(org.aswing.JSpacer(c));
      this.installListeners(org.aswing.JSpacer(c));
   }
   function uninstallUI(c)
   {
      this.uninstallDefaults(org.aswing.JSpacer(c));
      this.uninstallListeners(org.aswing.JSpacer(c));
   }
   function installDefaults(s)
   {
      org.aswing.LookAndFeel.installColors(s,"Spacer.background","Spacer.foreground");
      org.aswing.LookAndFeel.installBasicProperties(s,"Spacer.");
      org.aswing.LookAndFeel.installBorder(s,"Spacer.border");
   }
   function uninstallDefaults(s)
   {
      org.aswing.LookAndFeel.uninstallBorder(s);
   }
   function installListeners(s)
   {
   }
   function uninstallListeners(s)
   {
   }
   function getPreferredSize(c)
   {
      return c.getInsets().getOutsideSize(new org.aswing.geom.Dimension(0,0));
   }
}
