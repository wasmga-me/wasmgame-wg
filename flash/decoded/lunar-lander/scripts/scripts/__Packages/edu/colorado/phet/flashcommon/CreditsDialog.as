class edu.colorado.phet.flashcommon.CreditsDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var closeButton;
   var common;
   var tabHandler;
   var textArea;
   var textScroll;
   var window;
   function CreditsDialog()
   {
      super("credits",_level0.common.strings["get"]("Credits","Credits"));
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc3_ = "";
      var _loc7_ = "";
      _loc3_ += "<font size=\'17\'>" + this.common.strings["get"]("PhetDevelopmentTeam","PhET Development Team ") + "</font>\n";
      _loc3_ += this.common.getCreditsText();
      _loc3_ += "\n\n";
      var _loc4_ = null;
      if(_level0.common.simStrings.stringExists("ksu.credits"))
      {
         _loc4_ = _level0.common.simStrings["get"]("ksu.credits");
      }
      else if(_level0.common.simStrings.stringExists("translation.credits"))
      {
         _loc4_ = _level0.common.simStrings["get"]("translation.credits");
      }
      if(_loc4_ != null)
      {
         _loc3_ += "<font size=\'17\'>" + this.common.strings["get"]("TranslatedBy","Translated by") + "</font>\n";
         _loc3_ += _loc4_;
         _loc3_ += "\n\n";
      }
      _loc3_ += "<font size=\'17\'>" + this.common.strings["get"]("LicenseLibraries","Used Library Licensing Information:") + "</font>\n";
      var _loc6_ = "For AsWing A2:\n2005-2006(c) AsWing.org.\nAll rights reserved.\n\nRedistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:\n\n1) Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.\n\n2) Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.\n\n3) Neither the name AsWing.org nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.\n\n\nTHIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS \"AS IS\" AND ANY\nEXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF\nMERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL\nTHE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,\nSPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT\nOF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)\nHOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR\nTORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS\nSOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.";
      _loc3_ += _loc6_;
      this.textArea = new org.aswing.JTextArea(_loc3_,0,40);
      this.textArea.setHtml(true);
      this.textArea.setEditable(false);
      this.textArea.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      this.textArea.setWordWrap(true);
      this.textArea.setWidth(400);
      this.textArea.setBackground(this.common.backgroundColor);
      this.textArea.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,0,5)));
      this.textScroll = new org.aswing.JScrollPane(this.textArea,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED,org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED);
      this.textScroll.setPreferredSize(450,300);
      this.textScroll.setBorder(new org.aswing.border.EmptyBorder(new org.aswing.border.LineBorder(null,org.aswing.ASColor.GRAY,1,0),new org.aswing.Insets(5,5,5,5)));
      this.window.getContentPane().append(this.textScroll);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc5_ = new org.aswing.JPanel(new org.aswing.BoxLayout());
      this.closeButton = new org.aswing.JButton(this.common.strings["get"]("Close","Close"));
      this.closeButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.closeClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.closeButton,_loc5_);
      this.window.getContentPane().append(_loc5_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      this.displayMe();
   }
   function setupTabHandler()
   {
      var _loc2_ = new edu.colorado.phet.flashcommon.TabEntry(this.textArea.trigger_mc,edu.colorado.phet.flashcommon.TabHandler.HIGHLIGHT_LOCAL,this.textScroll.getVerticalScrollBar().target_mc);
      this.tabHandler.addEntry(_loc2_);
      this.tabHandler.registerKey(this.textArea.trigger_mc,34,function()
      {
         _level0.creditsDialog.scroll(10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,33,function()
      {
         _level0.creditsDialog.scroll(-10);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,38,function()
      {
         _level0.creditsDialog.scroll(-2);
      }
      );
      this.tabHandler.registerKey(this.textArea.trigger_mc,40,function()
      {
         _level0.creditsDialog.scroll(2);
      }
      );
      this.tabHandler.addAsWingButton(this.closeButton);
   }
   function scroll(amount)
   {
      var _loc2_ = this.textScroll.getViewport();
      _loc2_.setViewPosition(_loc2_.getViewPosition().move(0,amount));
   }
   function closeClicked(src)
   {
      this.manualClose();
   }
}
