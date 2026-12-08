class edu.colorado.phet.flashcommon.MessageDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var common;
   var okButton;
   var tabHandler;
   var window;
   function MessageDialog(title, message, ok)
   {
      super("message" + String(Math.round(Math.random() * 50000)),title);
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc6_ = message;
      var _loc3_ = new org.aswing.JTextArea(_loc6_,0,40);
      _loc3_.setHtml(true);
      _loc3_.setEditable(false);
      _loc3_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc3_.setWordWrap(true);
      _loc3_.setWidth(400);
      _loc3_.setBackground(this.common.backgroundColor);
      _loc3_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,0,5)));
      this.window.getContentPane().append(_loc3_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      if(ok)
      {
         this.okButton = new org.aswing.JButton(this.common.strings["get"]("OK","OK"));
      }
      else
      {
         this.okButton = new org.aswing.JButton(this.common.strings["get"]("Close","Close"));
      }
      this.okButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.closeClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.okButton,_loc5_);
      var _loc4_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc4_.append(_loc5_);
      this.window.getContentPane().append(_loc4_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      this.displayMe();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingButton(this.okButton);
   }
   function closeClicked(src)
   {
      this.manualClose();
   }
}
