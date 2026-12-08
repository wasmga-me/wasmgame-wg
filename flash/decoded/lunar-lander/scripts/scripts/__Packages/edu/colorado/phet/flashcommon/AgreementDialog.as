class edu.colorado.phet.flashcommon.AgreementDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var agreementScroll;
   var closeButton;
   var common;
   var displayMe;
   var manualClose;
   var tabHandler;
   var textArea;
   var window;
   function AgreementDialog()
   {
      super("agreement",_level0.common.strings["get"]("PhetSoftwareAgreement","PhET Software Agreement"));
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc3_ = "";
      var _loc6_ = "";
      _loc3_ += this.common.getAgreementText();
      _loc3_ += "\n\n";
      this.textArea = new org.aswing.JTextArea(_loc3_,0,40);
      this.textArea.setHtml(true);
      this.textArea.setEditable(false);
      this.textArea.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      this.textArea.setWordWrap(true);
      this.textArea.setWidth(400);
      this.textArea.setBackground(this.common.backgroundColor);
      this.textArea.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,0,5)));
      this.agreementScroll = new org.aswing.JScrollPane(this.textArea,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED);
      this.agreementScroll.setPreferredSize(400,300);
      this.agreementScroll.setBorder(new org.aswing.border.EmptyBorder(new org.aswing.border.LineBorder(null,org.aswing.ASColor.GRAY,1,0),new org.aswing.Insets(5,5,5,5)));
      this.window.getContentPane().append(this.agreementScroll);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      this.closeButton = new org.aswing.JButton(this.common.strings["get"]("Close","Close"));
      this.closeButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.closeClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.closeButton,_loc5_);
      var _loc4_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc4_.append(_loc5_);
      this.window.getContentPane().append(_loc4_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      this.displayMe();
   }
   function setupTabHandler()
   {
      var _loc2_ = new edu.colorado.phet.flashcommon.TabEntry(this.textArea.trigger_mc,edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_LOCAL,this.agreementScroll.getVerticalScrollBar().target_mc);
      this.tabHandler.addEntry(_loc2_);
      this.tabHandler.registerKey(this.textArea.trigger_mc,34,function()
      {
         _level0.agreementDialog.scroll(10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,33,function()
      {
         _level0.agreementDialog.scroll(-10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,38,function()
      {
         _level0.agreementDialog.scroll(-2);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,40,function()
      {
         _level0.agreementDialog.scroll(2);
      }
      );
      this.tabHandler.addAsWingButton(this.closeButton);
   }
   function scroll(amount)
   {
      var _loc2_ = this.agreementScroll.getViewport();
      _loc2_.setViewPosition(_loc2_.getViewPosition().move(0,amount));
   }
   function closeClicked(src)
   {
      this.manualClose();
   }
}
